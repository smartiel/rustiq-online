//! Pure-Rust synthesis core.
//!
//! Every routine in this module returns a [`CircuitOutput`] using only types
//! that compile on both `wasm32-unknown-unknown` and the host. The wasm-bindgen
//! shim in `lib.rs` is a thin layer that converts JS inputs into these calls
//! and serialises the result via `serde_wasm_bindgen`.

use serde::{Deserialize, Serialize};

use rustiq_core::structures::{
    CliffordCircuit, CliffordGate, GraphState, Metric, PauliSet, Tableau,
};
use rustiq_core::synthesis::clifford::codiagonalization::{
    codiagonalize, codiagonalize_subsetwise,
};
use rustiq_core::synthesis::clifford::graph_state::{
    synthesize_graph_state, synthesize_stabilizer_state,
};
use rustiq_core::synthesis::clifford::isometry::isometry_synthesis;
use rustiq_core::synthesis::pauli_network::{check_circuit, greedy_pauli_network};

use crate::parser::{parse_paulis, ParseError};
use crate::qasm::{parse_qasm, ParseError as QasmParseError};

/// LOCKED output schema. Field names must match the contract exactly.
#[derive(Debug, Serialize)]
pub struct GateOutput {
    pub name: &'static str,
    pub qubits: Vec<usize>,
}

#[derive(Debug, Serialize)]
pub struct MetricsOutput {
    pub entangling_count: usize,
    pub entangling_depth: usize,
    pub total_count: usize,
}

#[derive(Debug, Serialize)]
pub struct CircuitOutput {
    pub n_qubits: usize,
    pub gates: Vec<GateOutput>,
    pub metrics: MetricsOutput,
}

/// Errors produced by the synthesis core.
#[derive(Debug)]
pub enum SynthError {
    Parse(ParseError),
    Invalid(String),
}

impl std::fmt::Display for SynthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SynthError::Parse(e) => write!(f, "{}", e),
            SynthError::Invalid(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for SynthError {}

impl From<ParseError> for SynthError {
    fn from(value: ParseError) -> Self {
        SynthError::Parse(value)
    }
}

impl From<QasmParseError> for SynthError {
    fn from(value: QasmParseError) -> Self {
        // QasmParseError already includes its own line-prefixed message via
        // its Display impl; we route it through SynthError::Invalid so the
        // outer formatter doesn't double-wrap it.
        SynthError::Invalid(format!("{}", value))
    }
}

fn metric_from_str(name: &str) -> Result<Metric, SynthError> {
    Metric::from_string(name).map_err(SynthError::Invalid)
}

/// Convert a [`CliffordCircuit`] into our locked JSON schema.
pub fn circuit_to_output(circuit: &CliffordCircuit) -> CircuitOutput {
    let gates = circuit
        .gates
        .iter()
        .map(|g| match *g {
            CliffordGate::CNOT(i, j) => GateOutput {
                name: "CNOT",
                qubits: vec![i, j],
            },
            CliffordGate::CZ(i, j) => GateOutput {
                name: "CZ",
                qubits: vec![i, j],
            },
            CliffordGate::H(i) => GateOutput {
                name: "H",
                qubits: vec![i],
            },
            CliffordGate::S(i) => GateOutput {
                name: "S",
                qubits: vec![i],
            },
            CliffordGate::Sd(i) => GateOutput {
                name: "Sd",
                qubits: vec![i],
            },
            CliffordGate::SqrtX(i) => GateOutput {
                name: "SqrtX",
                qubits: vec![i],
            },
            CliffordGate::SqrtXd(i) => GateOutput {
                name: "SqrtXd",
                qubits: vec![i],
            },
        })
        .collect();
    // `entangling_depth` panics on a 0-qubit circuit because it calls
    // `.max().unwrap()` on an empty Vec, so we special-case it here.
    let (ent_count, ent_depth, total) = if circuit.nqbits == 0 {
        (0, 0, circuit.gates.len())
    } else {
        (
            circuit.entangling_count(),
            circuit.entangling_depth(),
            circuit.gates.len(),
        )
    };
    CircuitOutput {
        n_qubits: circuit.nqbits,
        gates,
        metrics: MetricsOutput {
            entangling_count: ent_count,
            entangling_depth: ent_depth,
            total_count: total,
        },
    }
}

/// Build a `Tableau` from `n` destabilizers followed by `n` stabilizers.
///
/// rustiq-core's `Tableau::new(n)` initialises 2n logicals where rows 0..n
/// are X-type (destabilizers) and rows n..2n are Z-type (stabilizers); we
/// honour the same ordering when calling `Tableau::from_operators`.
fn build_tableau(
    stabilizers: &[String],
    destabilizers: &[String],
) -> Result<Tableau, SynthError> {
    if stabilizers.len() != destabilizers.len() {
        return Err(SynthError::Invalid(format!(
            "stabilizers ({}) and destabilizers ({}) must have equal length",
            stabilizers.len(),
            destabilizers.len()
        )));
    }
    if stabilizers.is_empty() {
        return Err(SynthError::Invalid(
            "at least one (de)stabilizer is required".to_string(),
        ));
    }
    let (n_dest, parsed_dest) = parse_paulis(destabilizers)?;
    let (n_stab, parsed_stab) = parse_paulis(stabilizers)?;
    if n_dest != n_stab {
        return Err(SynthError::Invalid(format!(
            "destabilizer length {} does not match stabilizer length {}",
            n_dest, n_stab
        )));
    }
    if n_dest != stabilizers.len() {
        return Err(SynthError::Invalid(format!(
            "expected exactly n={} (de)stabilizers for n-qubit Tableau, got {}",
            n_dest,
            stabilizers.len()
        )));
    }
    // Order: X-logicals (destabilizers) first, then Z-logicals (stabilizers).
    let mut operators: Vec<(bool, String)> = Vec::with_capacity(2 * n_dest);
    for p in parsed_dest.into_iter() {
        operators.push((p.phase, p.body));
    }
    for p in parsed_stab.into_iter() {
        operators.push((p.phase, p.body));
    }
    Ok(Tableau::from_operators(&operators))
}

/// Synthesise a Clifford operator described by a QASM 2.0 program.
///
/// Parses `qasm` (Clifford-only subset), conjugates the identity tableau by
/// the resulting circuit to obtain the operator's tableau, then re-synthesises
/// it via [`isometry_synthesis`] for the chosen `metric`.
pub fn clifford_from_qasm(
    qasm: &str,
    metric: &str,
    niter: usize,
) -> Result<CircuitOutput, SynthError> {
    let metric = metric_from_str(metric)?;
    let parsed = parse_qasm(qasm)?;
    if parsed.nqbits == 0 {
        return Err(SynthError::Invalid(
            "QASM program declares 0 qubits".to_string(),
        ));
    }
    // Build the tableau by conjugating the identity with the parsed circuit.
    let tableau = Tableau::from_circuit(&parsed);
    let isometry = tableau.to_isometry();
    let circuit = isometry_synthesis(&isometry, &metric, niter);
    Ok(circuit_to_output(&circuit))
}

/// Synthesise a Clifford operator from stabilizer + destabilizer Pauli strings.
pub fn clifford(
    stabilizers: &[String],
    destabilizers: &[String],
    metric: &str,
    niter: usize,
) -> Result<CircuitOutput, SynthError> {
    let metric = metric_from_str(metric)?;
    let tableau = build_tableau(stabilizers, destabilizers)?;
    let isometry = tableau.to_isometry();
    let circuit = isometry_synthesis(&isometry, &metric, niter);
    Ok(circuit_to_output(&circuit))
}

/// Build a `GraphState` from a JS-shaped adjacency matrix (Vec<Vec<u8>>).
fn build_graph_state(adjacency: &[Vec<u8>]) -> Result<GraphState, SynthError> {
    let n = adjacency.len();
    if n == 0 {
        return Err(SynthError::Invalid(
            "adjacency matrix must be non-empty".to_string(),
        ));
    }
    let mut adj = vec![vec![false; n]; n];
    for (i, row) in adjacency.iter().enumerate() {
        if row.len() != n {
            return Err(SynthError::Invalid(format!(
                "adjacency matrix is not square: row {} has length {} (expected {})",
                i,
                row.len(),
                n
            )));
        }
        for (j, &v) in row.iter().enumerate() {
            if v != 0 && v != 1 {
                return Err(SynthError::Invalid(format!(
                    "adjacency[{}][{}] = {} is not 0 or 1",
                    i, j, v
                )));
            }
            adj[i][j] = v != 0;
        }
    }
    for i in 0..n {
        if adj[i][i] {
            return Err(SynthError::Invalid(format!(
                "adjacency matrix must have zero diagonal (adjacency[{}][{}] = 1)",
                i, i
            )));
        }
        for j in 0..n {
            if adj[i][j] != adj[j][i] {
                return Err(SynthError::Invalid(format!(
                    "adjacency matrix is not symmetric: adjacency[{}][{}] != adjacency[{}][{}]",
                    i, j, j, i
                )));
            }
        }
    }
    Ok(GraphState::from_adj(adj))
}

/// Synthesise a graph-state preparation circuit.
pub fn graph_state(
    adjacency: &[Vec<u8>],
    metric: &str,
    niter: usize,
) -> Result<CircuitOutput, SynthError> {
    let metric = metric_from_str(metric)?;
    let gs = build_graph_state(adjacency)?;
    let circuit = synthesize_graph_state(&gs, &metric, niter);
    Ok(circuit_to_output(&circuit))
}

/// Synthesise a stabilizer-state preparation circuit.
pub fn stabilizer_state(
    paulis: &[String],
    metric: &str,
    niter: usize,
) -> Result<CircuitOutput, SynthError> {
    let metric = metric_from_str(metric)?;
    if paulis.is_empty() {
        return Err(SynthError::Invalid(
            "at least one stabilizer is required".to_string(),
        ));
    }
    let (n, parsed) = parse_paulis(paulis)?;
    if parsed.len() != n {
        return Err(SynthError::Invalid(format!(
            "expected exactly n={} stabilizers for n-qubit state, got {}",
            n,
            parsed.len()
        )));
    }
    // PauliSet::from_slice ignores phases — but synthesize_stabilizer_state
    // doesn't either (the resulting state is defined up to a global phase),
    // so dropping signs is fine here. We still validate them via the parser.
    let bodies: Vec<String> = parsed.into_iter().map(|p| p.body).collect();
    let pset = PauliSet::from_slice(&bodies);
    let circuit = synthesize_stabilizer_state(&pset, &metric, niter);
    Ok(circuit_to_output(&circuit))
}

/// Parse Pauli strings and pack them into a [`PauliSet`].
///
/// Phases are kept (the parser still validates the leading `+`/`-`).
/// Returns the parsed bodies separately so that the caller can include them
/// in error messages keyed by 1-based line numbers.
fn build_pauli_set(paulis: &[String]) -> Result<(usize, Vec<String>, PauliSet), SynthError> {
    if paulis.is_empty() {
        return Err(SynthError::Invalid(
            "at least one Pauli string is required".to_string(),
        ));
    }
    let (n, parsed) = parse_paulis(paulis)?;
    let bodies: Vec<String> = parsed.iter().map(|p| p.body.clone()).collect();
    let mut pset = PauliSet::new(n);
    for p in parsed.into_iter() {
        pset.insert(&p.body, p.phase);
    }
    Ok((n, bodies, pset))
}

/// Verify that every pair of operators in `pset` pairwise commutes.
/// Returns the (1-based) line numbers of the first violating pair, in the
/// canonical phrasing reused by the wasm shim and the host tests.
fn ensure_pairwise_commuting(pset: &PauliSet) -> Result<(), SynthError> {
    let m = pset.len();
    for i in 0..m {
        for j in (i + 1)..m {
            if !pset.commute(i, j) {
                return Err(SynthError::Invalid(format!(
                    "Pauli at line {} and Pauli at line {} do not commute",
                    i + 1,
                    j + 1
                )));
            }
        }
    }
    Ok(())
}

/// Cap on `nshuffles` for `synthesize_pauli_network`. The synthesis runs the
/// inner greedy routine once per shuffle, so this guards against runaway work
/// from the JS layer.
const MAX_NSHUFFLES: usize = 50;
/// Cap on `niter` for the codiagonalization routines. Information-set decoding
/// runs `niter` times per qubit reduction step, so we keep the bound modest.
const MAX_NITER: usize = 1000;

/// Synthesise a co-diagonalising Clifford for a set of pairwise-commuting
/// Paulis. `metric` is `"count"` or `"depth"`.
pub fn codiag(
    paulis: &[String],
    metric: &str,
    niter: usize,
) -> Result<CircuitOutput, SynthError> {
    if niter > MAX_NITER {
        return Err(SynthError::Invalid(format!(
            "niter must be <= {}, got {}",
            MAX_NITER, niter
        )));
    }
    let metric = metric_from_str(metric)?;
    let (_n, _bodies, mut pset) = build_pauli_set(paulis)?;
    ensure_pairwise_commuting(&pset)?;
    let circuit = codiagonalize(&mut pset, &metric, niter);
    Ok(circuit_to_output(&circuit))
}

/// Synthesise a co-diagonalising Clifford using the subset-wise heuristic.
/// `k` is the maximum subset size considered (must be >= 1).
pub fn codiag_subsetwise(paulis: &[String], k: usize) -> Result<CircuitOutput, SynthError> {
    if k < 1 {
        return Err(SynthError::Invalid(
            "k must be >= 1 for codiagonalize_subsetwise".to_string(),
        ));
    }
    let (_n, _bodies, pset) = build_pauli_set(paulis)?;
    ensure_pairwise_commuting(&pset)?;
    let circuit = codiagonalize_subsetwise(&pset, k);
    Ok(circuit_to_output(&circuit))
}

/// Synthesise a Pauli-network Clifford circuit implementing the rotation
/// sequence given by `paulis`. `metric` is `"count"` or `"depth"`. The
/// remaining knobs are forwarded to `rustiq-core::greedy_pauli_network`.
#[allow(clippy::too_many_arguments)]
pub fn pauli_network(
    paulis: &[String],
    metric: &str,
    preserve_order: bool,
    nshuffles: usize,
    skip_sort: bool,
    fix_clifford: bool,
) -> Result<CircuitOutput, SynthError> {
    if nshuffles > MAX_NSHUFFLES {
        return Err(SynthError::Invalid(format!(
            "nshuffles must be <= {}, got {}",
            MAX_NSHUFFLES, nshuffles
        )));
    }
    let metric = metric_from_str(metric)?;
    let (_n, _bodies, pset) = build_pauli_set(paulis)?;
    let circuit = greedy_pauli_network(
        &pset,
        &metric,
        preserve_order,
        nshuffles,
        skip_sort,
        fix_clifford,
    );
    Ok(circuit_to_output(&circuit))
}

/// Result of `verify_pauli_network`. `ok == true` iff the circuit implements
/// the Pauli-rotation sequence described by `paulis`.
#[derive(Debug, Serialize)]
pub struct VerifyOutput {
    pub ok: bool,
    pub message: String,
}

/// Deserializable mirror of [`GateOutput`] used to receive a CircuitJSON gate
/// back from JS. We need this because `GateOutput::name` is a `&'static str`
/// which cannot be deserialized into.
#[derive(Debug, Deserialize)]
pub struct GateInput {
    pub name: String,
    pub qubits: Vec<usize>,
}

/// Deserializable mirror of [`CircuitOutput`]. `metrics` is intentionally
/// optional — verification only needs the gate list and qubit count, and the
/// caller may strip the metrics block before passing the object back.
#[derive(Debug, Deserialize)]
pub struct CircuitInput {
    pub n_qubits: usize,
    pub gates: Vec<GateInput>,
}

/// Reconstruct a `CliffordCircuit` from our locked CircuitJSON schema.
///
/// Mirrors the `circuit_to_output` mapping: we recognise exactly the gate
/// names produced by that function. Errors carry the offending gate index so
/// the JS layer can pinpoint a malformed payload.
pub fn circuit_from_input(out: &CircuitInput) -> Result<CliffordCircuit, SynthError> {
    let mut circuit = CliffordCircuit::new(out.n_qubits);
    for (idx, gate) in out.gates.iter().enumerate() {
        let qb = &gate.qubits;
        let arity_ok = match gate.name.as_str() {
            "CNOT" | "CZ" => qb.len() == 2,
            "H" | "S" | "Sd" | "SqrtX" | "SqrtXd" => qb.len() == 1,
            _ => {
                return Err(SynthError::Invalid(format!(
                    "gate {}: unknown gate name {:?}",
                    idx, gate.name
                )))
            }
        };
        if !arity_ok {
            return Err(SynthError::Invalid(format!(
                "gate {}: {} expects a different number of qubits, got {:?}",
                idx, gate.name, qb
            )));
        }
        for &q in qb {
            if q >= out.n_qubits {
                return Err(SynthError::Invalid(format!(
                    "gate {}: qubit index {} out of range (n_qubits = {})",
                    idx, q, out.n_qubits
                )));
            }
        }
        let g = match gate.name.as_str() {
            "CNOT" => CliffordGate::CNOT(qb[0], qb[1]),
            "CZ" => CliffordGate::CZ(qb[0], qb[1]),
            "H" => CliffordGate::H(qb[0]),
            "S" => CliffordGate::S(qb[0]),
            "Sd" => CliffordGate::Sd(qb[0]),
            "SqrtX" => CliffordGate::SqrtX(qb[0]),
            "SqrtXd" => CliffordGate::SqrtXd(qb[0]),
            _ => unreachable!(),
        };
        circuit.gates.push(g);
    }
    Ok(circuit)
}

/// Verify that `circuit` implements the rotation sequence described by
/// `paulis`. Wraps `rustiq_core::synthesis::pauli_network::check_circuit`,
/// which panics on mismatch — we capture that and return a structured result.
pub fn verify_pauli_network(
    paulis: &[String],
    circuit: &CircuitInput,
) -> Result<VerifyOutput, SynthError> {
    if paulis.is_empty() {
        return Err(SynthError::Invalid(
            "at least one Pauli string is required".to_string(),
        ));
    }
    // Validate input strings (length + alphabet) before doing anything else.
    let (n, parsed) = parse_paulis(paulis)?;
    if circuit.n_qubits != n {
        return Err(SynthError::Invalid(format!(
            "circuit n_qubits ({}) does not match Pauli string length ({})",
            circuit.n_qubits, n
        )));
    }
    let bodies: Vec<String> = parsed.into_iter().map(|p| p.body).collect();
    let cc = circuit_from_input(circuit)?;

    // Silence default panic prints (check_circuit's `assert!` would otherwise
    // dump to stderr in tests). Restore on the way out.
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        check_circuit(&bodies, &cc);
    }));
    std::panic::set_hook(prev_hook);

    match result {
        Ok(()) => Ok(VerifyOutput {
            ok: true,
            message: "Circuit implements the rotation sequence.".to_string(),
        }),
        Err(payload) => {
            let msg = if let Some(s) = payload.downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else {
                "verification failed".to_string()
            };
            Ok(VerifyOutput { ok: false, message: msg })
        }
    }
}

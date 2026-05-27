//! WebAssembly bindings for `rustiq-core` quantum-circuit synthesis.
//!
//! Three entry points are exported. Each accepts plain JS values, calls into
//! the pure-Rust `synth` module, and serialises the locked-schema response
//! through `serde_wasm_bindgen`. Errors (parsing, validation, internal) are
//! converted to JS exceptions via `JsError`.

pub mod parser;
pub mod qasm;
pub mod synth;

use wasm_bindgen::prelude::*;

fn to_js<T: serde::Serialize>(value: &T) -> Result<JsValue, JsError> {
    serde_wasm_bindgen::to_value(value).map_err(|e| JsError::new(&e.to_string()))
}

fn map_err<E: std::fmt::Display>(e: E) -> JsError {
    JsError::new(&e.to_string())
}

/// Synthesise a Clifford operator described by stabilizer/destabilizer pairs.
///
/// `stabilizers` and `destabilizers` are arrays of Pauli strings (one per
/// logical qubit). Both must have the same length and be of length `n` for an
/// `n`-qubit operator. `metric` is `"count"` or `"depth"`.
#[wasm_bindgen]
pub fn synthesize_clifford(
    stabilizers: Vec<String>,
    destabilizers: Vec<String>,
    metric: String,
    niter: u32,
) -> Result<JsValue, JsError> {
    let out = synth::clifford(&stabilizers, &destabilizers, &metric, niter as usize)
        .map_err(map_err)?;
    to_js(&out)
}

/// Synthesise a Clifford operator described by a QASM 2.0 program.
///
/// Accepts a Clifford-only subset of QASM 2.0 (cx, cz, h, s, sdg, sx, sxdg,
/// x, y, z, id). Other gates produce a `JsError` whose message includes the
/// 1-based source line number. `metric` is `"count"` or `"depth"`.
#[wasm_bindgen]
pub fn synthesize_clifford_from_qasm(
    qasm: String,
    metric: String,
    niter: usize,
) -> Result<JsValue, JsError> {
    let out = synth::clifford_from_qasm(&qasm, &metric, niter).map_err(map_err)?;
    to_js(&out)
}

/// Synthesise a graph-state preparation circuit.
///
/// `adjacency` is a symmetric, 0/1 matrix with zero diagonal; the resulting
/// circuit prepares the corresponding graph state from |0...0>.
#[wasm_bindgen]
pub fn synthesize_graph_state(
    adjacency: JsValue,
    metric: String,
    niter: u32,
) -> Result<JsValue, JsError> {
    let adj: Vec<Vec<u8>> = serde_wasm_bindgen::from_value(adjacency)
        .map_err(|e| JsError::new(&format!("invalid adjacency matrix: {}", e)))?;
    let out = synth::graph_state(&adj, &metric, niter as usize).map_err(map_err)?;
    to_js(&out)
}

/// Synthesise a stabilizer-state preparation circuit from `n` Pauli strings.
#[wasm_bindgen]
pub fn synthesize_stabilizer_state(
    paulis: Vec<String>,
    metric: String,
    niter: u32,
) -> Result<JsValue, JsError> {
    let out = synth::stabilizer_state(&paulis, &metric, niter as usize).map_err(map_err)?;
    to_js(&out)
}

/// Synthesise a co-diagonalising Clifford for a set of pairwise-commuting
/// Paulis. Returns a CircuitJSON object on success.
///
/// `metric` is `"count"` or `"depth"`. Returns an error if the input Paulis
/// are not pairwise commuting (the offending pair is named in the message).
#[wasm_bindgen]
pub fn synthesize_codiag(
    paulis: Vec<String>,
    metric: String,
    niter: usize,
) -> Result<JsValue, JsError> {
    let out = synth::codiag(&paulis, &metric, niter).map_err(map_err)?;
    to_js(&out)
}

/// Synthesise a co-diagonalising Clifford using the subset-wise heuristic.
///
/// `k` is the maximum subset size considered (must be >= 1). Returns an
/// error if the input Paulis are not pairwise commuting.
#[wasm_bindgen]
pub fn synthesize_codiag_subsetwise(
    paulis: Vec<String>,
    k: usize,
) -> Result<JsValue, JsError> {
    let out = synth::codiag_subsetwise(&paulis, k).map_err(map_err)?;
    to_js(&out)
}

/// Synthesise a Pauli-network Clifford circuit for a sequence of Pauli
/// rotations. `metric` is `"count"` or `"depth"`. The remaining knobs are
/// forwarded to `rustiq-core::greedy_pauli_network`.
#[wasm_bindgen]
pub fn synthesize_pauli_network(
    paulis: Vec<String>,
    metric: String,
    preserve_order: bool,
    nshuffles: usize,
    skip_sort: bool,
    fix_clifford: bool,
) -> Result<JsValue, JsError> {
    let out = synth::pauli_network(
        &paulis,
        &metric,
        preserve_order,
        nshuffles,
        skip_sort,
        fix_clifford,
    )
    .map_err(map_err)?;
    to_js(&out)
}

/// Verify that a CircuitJSON circuit implements the given Pauli-rotation
/// sequence. Returns `{ ok: bool, message: string }` — never throws on a
/// mismatched circuit, only on malformed input (bad Pauli string, bad gate
/// name, qubit out of range, etc.).
#[wasm_bindgen]
pub fn verify_pauli_network(
    paulis: Vec<String>,
    circuit: JsValue,
) -> Result<JsValue, JsError> {
    let parsed: synth::CircuitInput = serde_wasm_bindgen::from_value(circuit)
        .map_err(|e| JsError::new(&format!("invalid circuit JSON: {}", e)))?;
    let out = synth::verify_pauli_network(&paulis, &parsed).map_err(map_err)?;
    to_js(&out)
}

/// Crate version string. Useful smoke-test from JS: `version()` should
/// resolve to a non-empty string once the wasm module has loaded.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

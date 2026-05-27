//! Native (non-wasm) integration tests covering the synthesis core.
//!
//! These tests exercise the same `synth::*` functions that the wasm-bindgen
//! shim calls, but on the host target. We keep inputs small + deterministic
//! and assert sane structural properties (non-empty circuit on non-trivial
//! input, qubit-count consistency, the gate-count fields agreeing).

use rustiq_wasm::synth::{
    circuit_from_input, clifford, clifford_from_qasm, codiag, codiag_subsetwise, graph_state,
    pauli_network, stabilizer_state, verify_pauli_network, CircuitInput, CircuitOutput, GateInput,
};

use rustiq_core::structures::{CliffordCircuit, CliffordGate, Tableau};
use rustiq_core::synthesis::pauli_network::check_circuit;

/// Re-pack a `CircuitOutput` (the synth-side result type) into the
/// `CircuitInput` deserializer type, then feed it back through
/// `circuit_from_input` to obtain a `rustiq_core::CliffordCircuit`. This
/// mirrors the JS-roundtrip path, but on the host.
fn output_to_clifford_circuit(out: &CircuitOutput) -> rustiq_core::structures::CliffordCircuit {
    let input = CircuitInput {
        n_qubits: out.n_qubits,
        gates: out
            .gates
            .iter()
            .map(|g| GateInput {
                name: g.name.to_string(),
                qubits: g.qubits.clone(),
            })
            .collect(),
    };
    circuit_from_input(&input).expect("rebuilding circuit from CircuitOutput should succeed")
}

fn assert_basic_invariants(out: &CircuitOutput, expected_n: usize) {
    assert_eq!(out.n_qubits, expected_n, "n_qubits mismatch");
    let counted_entangling = out
        .gates
        .iter()
        .filter(|g| matches!(g.name, "CNOT" | "CZ"))
        .count();
    assert_eq!(
        counted_entangling, out.metrics.entangling_count,
        "metrics.entangling_count disagrees with gate list"
    );
    assert_eq!(
        out.gates.len(),
        out.metrics.total_count,
        "metrics.total_count disagrees with gate list"
    );
    for g in &out.gates {
        match g.name {
            "CNOT" | "CZ" => assert_eq!(g.qubits.len(), 2, "{} should have 2 qubits", g.name),
            "H" | "S" | "Sd" | "SqrtX" | "SqrtXd" => {
                assert_eq!(g.qubits.len(), 1, "{} should have 1 qubit", g.name)
            }
            other => panic!("unexpected gate name {:?}", other),
        }
        for &q in &g.qubits {
            assert!(q < out.n_qubits, "qubit index {} out of range", q);
        }
    }
}

#[test]
fn clifford_synthesis_produces_circuit() {
    // 2-qubit Hadamard-like Tableau: stabilizers {ZI, IZ}, destabilizers {XI, IX}.
    // This is the identity Tableau, so synthesis may or may not emit gates,
    // but we still want the call to succeed and obey our invariants.
    let stab = vec!["ZI".to_string(), "IZ".to_string()];
    let dest = vec!["XI".to_string(), "IX".to_string()];
    let out = clifford(&stab, &dest, "count", 1).expect("clifford count");
    assert_basic_invariants(&out, 2);

    // Non-trivial Tableau: swap the X and Z observables on qubit 0
    // (effectively a Hadamard on qubit 0). Synthesis should produce a
    // non-empty circuit because the input is not the identity.
    let stab = vec!["XI".to_string(), "IZ".to_string()];
    let dest = vec!["ZI".to_string(), "IX".to_string()];
    let out = clifford(&stab, &dest, "count", 1).expect("clifford non-trivial");
    assert_basic_invariants(&out, 2);
    assert!(
        !out.gates.is_empty(),
        "non-identity Clifford should produce gates"
    );
    assert!(
        out.metrics.total_count >= 1,
        "expected at least one gate, got {:?}",
        out.metrics
    );

    // Same input, depth metric.
    let out = clifford(&stab, &dest, "depth", 1).expect("clifford depth");
    assert_basic_invariants(&out, 2);
}

#[test]
fn graph_state_synthesis_produces_entanglement() {
    // Linear 4-qubit graph: 0-1, 1-2, 2-3.
    let adj: Vec<Vec<u8>> = vec![
        vec![0, 1, 0, 0],
        vec![1, 0, 1, 0],
        vec![0, 1, 0, 1],
        vec![0, 0, 1, 0],
    ];
    let out = graph_state(&adj, "count", 8).expect("graph_state count");
    assert_basic_invariants(&out, 4);
    assert!(
        out.metrics.entangling_count >= 1,
        "linear graph state must have at least one entangling gate, got {:?}",
        out.metrics
    );

    let out = graph_state(&adj, "depth", 8).expect("graph_state depth");
    assert_basic_invariants(&out, 4);
    assert!(out.metrics.entangling_count >= 1);
}

#[test]
fn stabilizer_state_synthesis_produces_circuit() {
    // 3-qubit GHZ stabilizers: XXX, ZZI, IZZ.
    let paulis = vec!["XXX".to_string(), "ZZI".to_string(), "IZZ".to_string()];
    let out = stabilizer_state(&paulis, "count", 8).expect("stabilizer_state count");
    assert_basic_invariants(&out, 3);
    assert!(
        out.metrics.entangling_count >= 1,
        "GHZ preparation must use entanglement, got {:?}",
        out.metrics
    );

    let out = stabilizer_state(&paulis, "depth", 8).expect("stabilizer_state depth");
    assert_basic_invariants(&out, 3);
    assert!(out.metrics.entangling_count >= 1);
}

#[test]
fn parser_errors_propagate() {
    let stab = vec!["ZI".to_string(), "IZQ".to_string()];
    let dest = vec!["XI".to_string(), "IX".to_string()];
    let err = clifford(&stab, &dest, "count", 1).unwrap_err();
    let msg = format!("{}", err);
    assert!(
        msg.contains("invalid character") || msg.contains("does not match"),
        "expected parse error, got: {}",
        msg
    );

    let err = clifford(&stab, &dest, "wat", 1).unwrap_err();
    assert!(format!("{}", err).contains("metric"));
}

#[test]
fn graph_state_validation() {
    // Non-symmetric.
    let adj: Vec<Vec<u8>> = vec![vec![0, 1], vec![0, 0]];
    assert!(graph_state(&adj, "count", 1).is_err());
    // Non-zero diagonal.
    let adj: Vec<Vec<u8>> = vec![vec![1, 0], vec![0, 0]];
    assert!(graph_state(&adj, "count", 1).is_err());
    // Non-binary.
    let adj: Vec<Vec<u8>> = vec![vec![0, 2], vec![2, 0]];
    assert!(graph_state(&adj, "count", 1).is_err());
}

#[test]
fn codiag_synthesis_produces_circuit() {
    // Pairwise-commuting trio (from the rustiq-core docstring).
    let paulis = vec!["XXX".to_string(), "ZXY".to_string(), "YXZ".to_string()];
    for metric in ["count", "depth"] {
        let out = codiag(&paulis, metric, 1).expect("codiag");
        assert_basic_invariants(&out, 3);
        assert!(
            !out.gates.is_empty(),
            "codiag {} should emit at least one gate, got {:?}",
            metric,
            out.metrics
        );
    }
}

#[test]
fn codiag_subsetwise_synthesis_produces_circuit() {
    let paulis = vec!["XXX".to_string(), "ZXY".to_string(), "YXZ".to_string()];
    for k in [2usize, 3] {
        let out = codiag_subsetwise(&paulis, k).expect("codiag_subsetwise");
        assert_basic_invariants(&out, 3);
        assert!(
            !out.gates.is_empty(),
            "codiag_subsetwise k={} should emit at least one gate, got {:?}",
            k,
            out.metrics
        );
    }
    // k must be >= 1.
    assert!(codiag_subsetwise(&paulis, 0).is_err());
}

#[test]
fn pauli_network_synthesis_passes_check_circuit() {
    let inputs = vec!["XX".to_string(), "ZZ".to_string(), "YY".to_string()];
    for metric in ["count", "depth"] {
        for preserve_order in [false, true] {
            let out = pauli_network(&inputs, metric, preserve_order, 0, false, false)
                .unwrap_or_else(|e| {
                    panic!(
                        "pauli_network metric={} preserve={} failed: {}",
                        metric, preserve_order, e
                    )
                });
            assert_basic_invariants(&out, 2);
            // Round-trip the synth output back to a CliffordCircuit and verify.
            let cc = output_to_clifford_circuit(&out);
            check_circuit(&inputs, &cc); // panics on mismatch
        }
    }
    // Cap on nshuffles is enforced.
    assert!(pauli_network(&inputs, "count", false, 1000, false, false).is_err());
}

#[test]
fn verify_pauli_network_round_trip() {
    let inputs = vec!["XX".to_string(), "ZZ".to_string(), "YY".to_string()];
    let out = pauli_network(&inputs, "count", false, 0, false, false).expect("pauli_network");
    let circ_input = CircuitInput {
        n_qubits: out.n_qubits,
        gates: out
            .gates
            .iter()
            .map(|g| GateInput {
                name: g.name.to_string(),
                qubits: g.qubits.clone(),
            })
            .collect(),
    };
    let v = verify_pauli_network(&inputs, &circ_input).expect("verify");
    assert!(v.ok, "expected ok=true, got message: {}", v.message);

    // Now corrupt the circuit by dropping every gate. check_circuit should
    // panic, and we should observe ok=false.
    let empty = CircuitInput {
        n_qubits: out.n_qubits,
        gates: vec![],
    };
    let v = verify_pauli_network(&inputs, &empty).expect("verify empty");
    assert!(!v.ok, "expected ok=false for empty circuit");
    assert!(
        !v.message.is_empty(),
        "expected a non-empty failure message"
    );
}

#[test]
fn non_commuting_codiag_input_errors_cleanly() {
    // XX and ZX anticommute on qubit 0.
    let paulis = vec!["XX".to_string(), "ZX".to_string()];
    let err = codiag(&paulis, "count", 1).unwrap_err();
    let msg = format!("{}", err);
    assert!(
        msg.contains("commute"),
        "expected error mentioning 'commute', got: {}",
        msg
    );

    let err = codiag_subsetwise(&paulis, 2).unwrap_err();
    let msg = format!("{}", err);
    assert!(
        msg.contains("commute"),
        "expected error mentioning 'commute' from subsetwise, got: {}",
        msg
    );
}

// --- QASM 2.0 -> Clifford synthesis ----------------------------------------

/// Hand-rolled QASM2 serializer used purely by these tests; mirrors the
/// JS-side gate-name mapping in web/src/lib/qasm.ts.
fn clifford_circuit_to_qasm(c: &CliffordCircuit) -> String {
    let mut s = String::new();
    s.push_str("OPENQASM 2.0;\n");
    s.push_str("include \"qelib1.inc\";\n");
    s.push_str(&format!("qreg q[{}];\n", c.nqbits));
    for g in &c.gates {
        match g {
            CliffordGate::CNOT(i, j) => s.push_str(&format!("cx q[{}],q[{}];\n", i, j)),
            CliffordGate::CZ(i, j) => s.push_str(&format!("cz q[{}],q[{}];\n", i, j)),
            CliffordGate::H(i) => s.push_str(&format!("h q[{}];\n", i)),
            CliffordGate::S(i) => s.push_str(&format!("s q[{}];\n", i)),
            CliffordGate::Sd(i) => s.push_str(&format!("sdg q[{}];\n", i)),
            CliffordGate::SqrtX(i) => s.push_str(&format!("sx q[{}];\n", i)),
            CliffordGate::SqrtXd(i) => s.push_str(&format!("sxdg q[{}];\n", i)),
        }
    }
    s
}

#[test]
fn qasm_round_trip_synthesizes_clifford() {
    // Fixed 3-qubit Clifford circuit (a small GHZ-like preparation).
    let mut input = CliffordCircuit::new(3);
    input.gates.push(CliffordGate::H(0));
    input.gates.push(CliffordGate::CNOT(0, 1));
    input.gates.push(CliffordGate::CNOT(1, 2));
    input.gates.push(CliffordGate::S(2));

    let qasm = clifford_circuit_to_qasm(&input);
    let out = clifford_from_qasm(&qasm, "count", 1).expect("clifford_from_qasm");
    assert_basic_invariants(&out, 3);
    assert!(
        !out.gates.is_empty(),
        "non-identity Clifford should produce gates, got {:?}",
        out.metrics
    );

    // The synthesized circuit should realize the same Clifford operator as
    // the input — i.e. their tableaux must agree.
    let resynth = output_to_clifford_circuit(&out);
    let tab_input = Tableau::from_circuit(&input);
    let tab_out = Tableau::from_circuit(&resynth);
    assert_eq!(
        tab_input, tab_out,
        "round-trip tableau mismatch: input {:?} vs synthesized {:?}",
        tab_input, tab_out
    );
}

#[test]
fn qasm_rejects_non_clifford_gates() {
    let src = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg q[1];\nrz(0.1) q[0];\n";
    let err = clifford_from_qasm(src, "count", 1).unwrap_err();
    let msg = format!("{}", err);
    assert!(msg.contains("line 4"), "expected line 4 in {:?}", msg);
    assert!(msg.contains("rz"), "expected gate name `rz` in {:?}", msg);

    // T gate is also rejected.
    let src = "qreg q[1];\nt q[0];\n";
    let err = clifford_from_qasm(src, "count", 1).unwrap_err();
    let msg = format!("{}", err);
    assert!(msg.contains("line 2"), "expected line 2 in {:?}", msg);
    assert!(msg.contains("`t`") || msg.contains(" t "), "expected `t` mentioned in {:?}", msg);
}

#[test]
fn qasm_handles_xyz_lowering() {
    let src = "qreg q[1];\nx q[0];\nz q[0];\ny q[0];\n";
    let out = clifford_from_qasm(src, "count", 1).expect("xyz lowering");
    assert_basic_invariants(&out, 1);
    // xyz on a single qubit is a non-trivial single-qubit Clifford, so we
    // expect at least one gate after re-synthesis.
    assert!(
        !out.gates.is_empty(),
        "expected non-empty circuit for x;z;y, got {:?}",
        out.metrics
    );
}

#[test]
fn qasm_rejects_missing_qreg() {
    let src = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nh q[0];\n";
    let err = clifford_from_qasm(src, "count", 1).unwrap_err();
    let msg = format!("{}", err);
    // Either the parser surfaces the "before qreg" error, or the post-parse
    // "no qreg" check; both are acceptable and both mention `qreg`.
    assert!(
        msg.contains("qreg"),
        "expected error mentioning `qreg`, got: {}",
        msg
    );
}

// Locked contract — must stay byte-for-byte identical to what the rustiq-wasm
// crate emits via wasm-bindgen, since src/lib/rustiq.ts will eventually import
// the real implementation in place of the mock.

export type GateName =
  | "CNOT"
  | "CZ"
  | "H"
  | "S"
  | "Sd"
  | "SqrtX"
  | "SqrtXd";

export interface Gate {
  name: GateName;
  qubits: number[];
}

export interface CircuitMetrics {
  entangling_count: number;
  entangling_depth: number;
  total_count: number;
}

export interface CircuitJSON {
  n_qubits: number;
  gates: Gate[];
  metrics: CircuitMetrics;
}

export type Metric = "count" | "depth";

export type RoutineName =
  | "clifford"
  | "graph_state"
  | "stabilizer_state"
  | "codiag"
  | "codiag_subsetwise"
  | "pauli_network";

export interface VerifyResult {
  ok: boolean;
  message: string;
}

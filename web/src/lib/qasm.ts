import type { CircuitJSON, GateName } from "./types";

const QASM_NAMES: Record<GateName, string> = {
  CNOT: "cx",
  CZ: "cz",
  H: "h",
  S: "s",
  Sd: "sdg",
  SqrtX: "sx",
  SqrtXd: "sxdg",
};

export function circuitToQasm2(circuit: CircuitJSON): string {
  const lines: string[] = [];
  lines.push("OPENQASM 2.0;");
  lines.push('include "qelib1.inc";');
  lines.push(`qreg q[${circuit.n_qubits}];`);
  for (const gate of circuit.gates) {
    const op = QASM_NAMES[gate.name];
    if (!op) {
      throw new Error(`Unsupported gate name for QASM2 export: ${gate.name}`);
    }
    const qs = gate.qubits.map((q) => `q[${q}]`).join(",");
    lines.push(`${op} ${qs};`);
  }
  return lines.join("\n") + "\n";
}

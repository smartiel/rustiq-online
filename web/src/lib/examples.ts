// Demo datasets for the "Load example" button.

export const ghz5Stabilizers: string[] = [
  "XXXXX",
  "ZZIII",
  "IZZII",
  "IIZZI",
  "IIIZZ",
];

export const path4Adjacency: number[][] = [
  [0, 1, 0, 0],
  [1, 0, 1, 0],
  [0, 1, 0, 1],
  [0, 0, 1, 0],
];

export const cliffordExampleStabilizers: string[] = ["XI", "IX"];
export const cliffordExampleDestabilizers: string[] = ["ZI", "IZ"];

// Three pairwise-commuting 3-qubit Paulis (codiagonalization-friendly).
export const codiagExample: string[] = ["XXX", "ZXY", "YXZ"];

// Smallest meaningful Pauli network input (rotation sequence on 2 qubits).
export const pauliNetworkSmall: string[] = ["XX", "ZZ", "YY"];

// 4-qubit Trotter-style rotation step: nearest-neighbour ZZ couplings + a
// transverse-field XXXX kick. Picked to give a non-trivial synthesised circuit.
export const pauliNetworkMedium: string[] = ["ZZII", "IZZI", "IIZZ", "XXXX"];

export function adjacencyToText(m: number[][]): string {
  return m.map((row) => row.join(" ")).join("\n");
}

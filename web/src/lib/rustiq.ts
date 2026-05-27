// Public TypeScript surface for the synthesis routines.
// Real wasm-bindgen implementation: see ../wasm/rustiq_wasm.{js,d.ts} produced
// by `npm run build:wasm`.

import init, * as wasm from "../wasm/rustiq_wasm";
import type { CircuitJSON, Metric, VerifyResult } from "./types";

export type {
  CircuitJSON,
  Gate,
  GateName,
  CircuitMetrics,
  Metric,
  RoutineName,
  VerifyResult,
} from "./types";

let initPromise: Promise<unknown> | null = null;
function ensureReady(): Promise<unknown> {
  if (!initPromise) {
    initPromise = init();
  }
  return initPromise;
}

export async function synthesize_clifford(
  stabilizers: string[],
  destabilizers: string[],
  metric: Metric,
  niter: number,
): Promise<CircuitJSON> {
  await ensureReady();
  return wasm.synthesize_clifford(
    stabilizers,
    destabilizers,
    metric,
    niter,
  ) as CircuitJSON;
}

export async function synthesize_graph_state(
  adjacency: number[][],
  metric: Metric,
  niter: number,
): Promise<CircuitJSON> {
  await ensureReady();
  return wasm.synthesize_graph_state(adjacency, metric, niter) as CircuitJSON;
}

export async function synthesize_stabilizer_state(
  paulis: string[],
  metric: Metric,
  niter: number,
): Promise<CircuitJSON> {
  await ensureReady();
  return wasm.synthesize_stabilizer_state(paulis, metric, niter) as CircuitJSON;
}

export async function synthesize_codiag(
  paulis: string[],
  metric: Metric,
  niter: number,
): Promise<CircuitJSON> {
  await ensureReady();
  return wasm.synthesize_codiag(paulis, metric, niter) as CircuitJSON;
}

export async function synthesize_codiag_subsetwise(
  paulis: string[],
  k: number,
): Promise<CircuitJSON> {
  await ensureReady();
  return wasm.synthesize_codiag_subsetwise(paulis, k) as CircuitJSON;
}

export async function synthesize_pauli_network(
  paulis: string[],
  metric: Metric,
  preserve_order: boolean,
  nshuffles: number,
  skip_sort: boolean,
  fix_clifford: boolean,
): Promise<CircuitJSON> {
  await ensureReady();
  return wasm.synthesize_pauli_network(
    paulis,
    metric,
    preserve_order,
    nshuffles,
    skip_sort,
    fix_clifford,
  ) as CircuitJSON;
}

export async function verify_pauli_network(
  paulis: string[],
  circuit: CircuitJSON,
): Promise<VerifyResult> {
  await ensureReady();
  return wasm.verify_pauli_network(paulis, circuit) as VerifyResult;
}

// Lightweight pre-flight helpers used by the UI to surface friendly error
// messages without round-tripping through wasm.

export function stripSign(p: string): string {
  if (p.length === 0) return p;
  const c = p.charCodeAt(0);
  if (c === 0x2b /* + */ || c === 0x2d /* - */) return p.slice(1);
  return p;
}

export function validatePaulis(paulis: string[], label: string): void {
  if (!Array.isArray(paulis)) {
    throw new Error(`${label}: expected an array of Pauli strings`);
  }
  let width = -1;
  for (let i = 0; i < paulis.length; i++) {
    const raw = paulis[i];
    if (typeof raw !== "string") {
      throw new Error(`${label}[${i}]: not a string`);
    }
    const body = stripSign(raw);
    if (body.length === 0) {
      throw new Error(`${label}[${i}]: empty Pauli string`);
    }
    if (!/^[IXYZ]+$/.test(body)) {
      throw new Error(
        `${label}[${i}] = "${raw}": only +/- and characters I,X,Y,Z are allowed`,
      );
    }
    if (width === -1) {
      width = body.length;
    } else if (body.length !== width) {
      throw new Error(
        `${label}: inconsistent width (line ${i + 1} has length ${body.length}, expected ${width})`,
      );
    }
  }
}

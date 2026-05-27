// Reference implementation that will replace ./rustiq.ts once the wasm-pack
// output for the rustiq-wasm crate lands at ./wasm/rustiq_wasm.{js,d.ts} +
// rustiq_wasm_bg.wasm.
//
// Swap-in plan:
//   1. Run `npm run build:wasm` (delegates to `wasm-pack build --target web`
//      in ../rustiq-wasm) so that ./wasm/ exists.
//   2. Replace src/lib/rustiq.ts with the implementation below (i.e. rename
//      this file to rustiq.ts).
//
// The exported function signatures and the CircuitJSON type stay identical,
// so no UI code needs to change.

/*

import init, * as wasm from "../wasm/rustiq_wasm";
import type { CircuitJSON, Metric } from "./types";

export type {
  CircuitJSON,
  Gate,
  GateName,
  CircuitMetrics,
  Metric,
  RoutineName,
} from "./types";

let initPromise: Promise<unknown> | null = null;
function ensureReady(): Promise<unknown> {
  if (!initPromise) {
    // wasm-pack --target web returns a default-export init() that fetches the
    // sibling .wasm. Vite's default asset handling resolves the fetch URL.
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

*/

export {};

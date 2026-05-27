// Web Worker that hosts the wasm-bindgen synthesis routines so long-running
// calls (e.g. greedy_pauli_network with high nshuffles) don't freeze the UI.
//
// Protocol:
//   main -> worker: { id: number, fn: string, args: unknown[] }
//   worker -> main: { id, ok: true, result } | { id, ok: false, error: string }

import init, * as wasm from "../wasm/rustiq_wasm";

// Whitelisted exports. Includes `synthesize_clifford_from_qasm` which is being
// added in parallel by Agent F; if it isn't on the wasm module yet the dispatch
// path below errors with "unknown wasm export: <fn>".
const ALLOWED_FNS = new Set<string>([
  "synthesize_clifford",
  "synthesize_graph_state",
  "synthesize_stabilizer_state",
  "synthesize_codiag",
  "synthesize_codiag_subsetwise",
  "synthesize_pauli_network",
  "verify_pauli_network",
  "synthesize_clifford_from_qasm",
]);

let readyPromise: Promise<unknown> | null = null;
function ensureReady(): Promise<unknown> {
  if (!readyPromise) {
    readyPromise = init();
  }
  return readyPromise;
}

interface RequestMessage {
  id: number;
  fn: string;
  args: unknown[];
}

self.addEventListener("message", async (event: MessageEvent<RequestMessage>) => {
  const { id, fn, args } = event.data ?? ({} as RequestMessage);
  try {
    if (!ALLOWED_FNS.has(fn)) {
      throw new Error(`unknown wasm export: ${fn}`);
    }
    await ensureReady();
    const target = (wasm as unknown as Record<string, unknown>)[fn];
    if (typeof target !== "function") {
      throw new Error(`unknown wasm export: ${fn}`);
    }
    const result = (target as (...a: unknown[]) => unknown)(...args);
    (self as unknown as Worker).postMessage({ id, ok: true, result });
  } catch (e) {
    const message = e instanceof Error ? e.message : String(e);
    (self as unknown as Worker).postMessage({ id, ok: false, error: message });
  }
});

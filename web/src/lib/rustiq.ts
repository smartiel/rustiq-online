// Public TypeScript surface for the synthesis routines.
//
// All wasm calls are dispatched onto a Web Worker (lib/rustiq.worker.ts) so
// long-running synthesis (e.g. greedy_pauli_network with high nshuffles)
// doesn't freeze the UI. The public function signatures match the wasm-bindgen
// exports so callers don't need to care.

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

// Worker plumbing ------------------------------------------------------------

interface PendingRequest {
  resolve: (value: unknown) => void;
  reject: (error: Error) => void;
}

let worker: Worker | null = null;
let nextId = 1;
const pending = new Map<number, PendingRequest>();

// A Rust panic that reaches wasm traps the instance with an "unreachable"
// (or RuntimeError / out-of-bounds) error, after which every subsequent call
// into that instance returns the same trap. Recognise these and tear down the
// worker so the next call respawns a fresh wasm module.
function looksLikeWasmTrap(message: string): boolean {
  return /unreachable|RuntimeError|memory access|out of bounds/i.test(message);
}

function ensureWorker(): Worker {
  if (worker) return worker;
  const w = new Worker(new URL("./rustiq.worker.ts", import.meta.url), {
    type: "module",
  });
  w.addEventListener(
    "message",
    (event: MessageEvent<{ id: number; ok: boolean; result?: unknown; error?: string }>) => {
      const { id, ok, result, error } = event.data;
      const p = pending.get(id);
      if (!p) return;
      pending.delete(id);
      if (ok) {
        p.resolve(result);
        return;
      }
      const message = error ?? "unknown error";
      if (looksLikeWasmTrap(message) && worker) {
        // Poison: kill the worker, fail any other in-flight requests, the
        // next runOnWorker call will respawn a fresh instance.
        worker.terminate();
        worker = null;
        for (const other of pending.values()) other.reject(new Error(message));
        pending.clear();
      }
      p.reject(new Error(message));
    },
  );
  w.addEventListener("error", (e) => {
    const message = e.message || "worker crashed";
    for (const p of pending.values()) p.reject(new Error(message));
    pending.clear();
    worker = null;
  });
  worker = w;
  return w;
}

function runOnWorker<T>(fn: string, args: unknown[]): Promise<T> {
  const w = ensureWorker();
  const id = nextId++;
  return new Promise<T>((resolve, reject) => {
    pending.set(id, { resolve: resolve as (v: unknown) => void, reject });
    w.postMessage({ id, fn, args });
  });
}

// Cancel any in-flight synthesis. Terminates and respawns the worker on the
// next call. Pending promises reject with `Error("cancelled")`.
export function cancel(): void {
  if (!worker) return;
  worker.terminate();
  worker = null;
  for (const p of pending.values()) p.reject(new Error("cancelled"));
  pending.clear();
}

// Public API -----------------------------------------------------------------

export function synthesize_clifford(
  stabilizers: string[],
  destabilizers: string[],
  metric: Metric,
  niter: number,
): Promise<CircuitJSON> {
  return runOnWorker("synthesize_clifford", [stabilizers, destabilizers, metric, niter]);
}

export function synthesize_graph_state(
  adjacency: number[][],
  metric: Metric,
  niter: number,
): Promise<CircuitJSON> {
  return runOnWorker("synthesize_graph_state", [adjacency, metric, niter]);
}

export function synthesize_stabilizer_state(
  paulis: string[],
  metric: Metric,
  niter: number,
): Promise<CircuitJSON> {
  return runOnWorker("synthesize_stabilizer_state", [paulis, metric, niter]);
}

export function synthesize_codiag(
  paulis: string[],
  metric: Metric,
  niter: number,
): Promise<CircuitJSON> {
  return runOnWorker("synthesize_codiag", [paulis, metric, niter]);
}

export function synthesize_codiag_subsetwise(
  paulis: string[],
  k: number,
): Promise<CircuitJSON> {
  return runOnWorker("synthesize_codiag_subsetwise", [paulis, k]);
}

export function synthesize_pauli_network(
  paulis: string[],
  metric: Metric,
  preserve_order: boolean,
  nshuffles: number,
  skip_sort: boolean,
  fix_clifford: boolean,
): Promise<CircuitJSON> {
  return runOnWorker("synthesize_pauli_network", [
    paulis,
    metric,
    preserve_order,
    nshuffles,
    skip_sort,
    fix_clifford,
  ]);
}

export function verify_pauli_network(
  paulis: string[],
  circuit: CircuitJSON,
): Promise<VerifyResult> {
  return runOnWorker("verify_pauli_network", [paulis, circuit]);
}

export function synthesize_clifford_from_qasm(
  qasm: string,
  metric: Metric,
  niter: number,
): Promise<CircuitJSON> {
  return runOnWorker("synthesize_clifford_from_qasm", [qasm, metric, niter]);
}

// Append new wasm-bindgen-backed exports below using the runOnWorker(...) helper.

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

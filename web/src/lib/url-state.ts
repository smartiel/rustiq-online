// URL fragment ↔ app-state codec. Encodes the active routine + all inputs +
// all knobs so a single permalink reproduces the synthesis problem.
//
// Format: a leading schema version + url-encoded params. Multi-line text
// fields are URI-encoded. We use the URL fragment (location.hash) so the
// state never reaches the server.

const SCHEMA_VERSION = "1";

export interface AppState {
  // Routine selection
  picker: "clifford" | "graph_state" | "stabilizer_state" | "codiag" | "pauli_network";

  // Shared knobs
  metric: "count" | "depth";
  niter: number;

  // Per-routine textareas
  stabilizerOnlyText: string;
  cliffordStabilizersText: string;
  cliffordDestabilizersText: string;
  adjacencyText: string;
  codiagText: string;
  pauliNetworkText: string;

  // Codiag
  codiagAlgo: "greedy" | "subsetwise";
  codiagMetric: "count" | "depth";
  codiagNiter: number;
  codiagK: number;

  // Pauli network
  pnMetric: "count" | "depth";
  pnNshuffles: number;
  pnPreserveOrder: boolean;
  pnSkipSort: boolean;
  pnFixClifford: boolean;
}

const KEYS: Array<keyof AppState> = [
  "picker",
  "metric",
  "niter",
  "stabilizerOnlyText",
  "cliffordStabilizersText",
  "cliffordDestabilizersText",
  "adjacencyText",
  "codiagText",
  "pauliNetworkText",
  "codiagAlgo",
  "codiagMetric",
  "codiagNiter",
  "codiagK",
  "pnMetric",
  "pnNshuffles",
  "pnPreserveOrder",
  "pnSkipSort",
  "pnFixClifford",
];

function shouldEmit(key: keyof AppState, value: unknown, picker: AppState["picker"]): boolean {
  // Only emit textareas relevant to the active routine. Saves space and keeps
  // permalinks readable.
  if (key === "stabilizerOnlyText") return picker === "stabilizer_state";
  if (key === "cliffordStabilizersText" || key === "cliffordDestabilizersText") return picker === "clifford";
  if (key === "adjacencyText") return picker === "graph_state";
  if (key === "codiagText" || key === "codiagAlgo" || key === "codiagMetric" || key === "codiagNiter" || key === "codiagK") return picker === "codiag";
  if (key === "pauliNetworkText" || key === "pnMetric" || key === "pnNshuffles" || key === "pnPreserveOrder" || key === "pnSkipSort" || key === "pnFixClifford") return picker === "pauli_network";
  if (key === "metric" || key === "niter") return picker === "clifford" || picker === "graph_state" || picker === "stabilizer_state";
  return value !== undefined && value !== null;
}

export function encodeState(state: AppState): string {
  const params = new URLSearchParams();
  params.set("v", SCHEMA_VERSION);
  for (const key of KEYS) {
    const value = state[key];
    if (!shouldEmit(key, value, state.picker)) continue;
    if (typeof value === "boolean") {
      params.set(key, value ? "1" : "0");
    } else if (typeof value === "number") {
      params.set(key, String(value));
    } else if (typeof value === "string" && value.length > 0) {
      params.set(key, value);
    }
  }
  // 4 KB cap — silently truncate textareas if exceeded.
  let encoded = params.toString();
  if (encoded.length > 4096) {
    // Drop the largest textarea fields one at a time.
    const dropOrder: Array<keyof AppState> = [
      "pauliNetworkText",
      "codiagText",
      "stabilizerOnlyText",
      "cliffordDestabilizersText",
      "cliffordStabilizersText",
      "adjacencyText",
    ];
    for (const k of dropOrder) {
      if (encoded.length <= 4096) break;
      params.delete(k);
      encoded = params.toString();
    }
  }
  return encoded;
}

export function decodeState(hash: string): Partial<AppState> {
  const trimmed = hash.startsWith("#") ? hash.slice(1) : hash;
  if (trimmed.length === 0) return {};
  const params = new URLSearchParams(trimmed);
  if (params.get("v") !== SCHEMA_VERSION) return {};

  const out: Partial<AppState> = {};

  const str = (k: keyof AppState): string | undefined => params.get(k) ?? undefined;
  const num = (k: keyof AppState): number | undefined => {
    const v = params.get(k);
    if (v == null) return undefined;
    const n = Number(v);
    return Number.isFinite(n) ? n : undefined;
  };
  const bool = (k: keyof AppState): boolean | undefined => {
    const v = params.get(k);
    if (v == null) return undefined;
    return v === "1" || v === "true";
  };
  const oneOf = <T extends string>(k: keyof AppState, allowed: readonly T[]): T | undefined => {
    const v = params.get(k);
    if (v == null) return undefined;
    return (allowed as readonly string[]).includes(v) ? (v as T) : undefined;
  };

  const picker = oneOf("picker", ["clifford", "graph_state", "stabilizer_state", "codiag", "pauli_network"] as const);
  if (picker) out.picker = picker;

  const metric = oneOf("metric", ["count", "depth"] as const);
  if (metric) out.metric = metric;
  const niter = num("niter");
  if (niter !== undefined) out.niter = niter;

  for (const k of [
    "stabilizerOnlyText",
    "cliffordStabilizersText",
    "cliffordDestabilizersText",
    "adjacencyText",
    "codiagText",
    "pauliNetworkText",
  ] as const) {
    const v = str(k);
    if (v !== undefined) out[k] = v;
  }

  const codiagAlgo = oneOf("codiagAlgo", ["greedy", "subsetwise"] as const);
  if (codiagAlgo) out.codiagAlgo = codiagAlgo;
  const codiagMetric = oneOf("codiagMetric", ["count", "depth"] as const);
  if (codiagMetric) out.codiagMetric = codiagMetric;
  const codiagNiter = num("codiagNiter");
  if (codiagNiter !== undefined) out.codiagNiter = codiagNiter;
  const codiagK = num("codiagK");
  if (codiagK !== undefined) out.codiagK = codiagK;

  const pnMetric = oneOf("pnMetric", ["count", "depth"] as const);
  if (pnMetric) out.pnMetric = pnMetric;
  const pnNshuffles = num("pnNshuffles");
  if (pnNshuffles !== undefined) out.pnNshuffles = pnNshuffles;
  const pnPreserveOrder = bool("pnPreserveOrder");
  if (pnPreserveOrder !== undefined) out.pnPreserveOrder = pnPreserveOrder;
  const pnSkipSort = bool("pnSkipSort");
  if (pnSkipSort !== undefined) out.pnSkipSort = pnSkipSort;
  const pnFixClifford = bool("pnFixClifford");
  if (pnFixClifford !== undefined) out.pnFixClifford = pnFixClifford;

  return out;
}

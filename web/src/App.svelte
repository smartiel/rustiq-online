<script lang="ts">
  import { onMount } from "svelte";
  import CliffordForm from "./components/CliffordForm.svelte";
  import GraphStateForm from "./components/GraphStateForm.svelte";
  import StabilizerStateForm from "./components/StabilizerStateForm.svelte";
  import CodiagForm from "./components/CodiagForm.svelte";
  import PauliNetworkForm from "./components/PauliNetworkForm.svelte";
  import ResultPanel from "./components/ResultPanel.svelte";
  import SweepPanel, { type SweepRun } from "./components/SweepPanel.svelte";

  import {
    cancel,
    synthesize_clifford,
    synthesize_clifford_from_qasm,
    synthesize_graph_state,
    synthesize_stabilizer_state,
    synthesize_codiag,
    synthesize_codiag_subsetwise,
    synthesize_pauli_network,
  } from "./lib/rustiq";
  import type { CircuitJSON, Metric, RoutineName } from "./lib/types";
  import { parseAdjacency, parsePauliList } from "./lib/parse";
  import {
    adjacencyToText,
    cliffordExampleDestabilizers,
    cliffordExampleStabilizers,
    codiagExample,
    ghz5Stabilizers,
    path4Adjacency,
    pauliNetworkMedium,
  } from "./lib/examples";
  import { decodeState, encodeState, type AppState } from "./lib/url-state";
  import {
    randomAdjacency,
    randomCliffordTableau,
    randomCommutingPauliSet,
    randomPauliRotationSequence,
  } from "./lib/random";

  // Picker IDs: codiag-form covers both greedy and subsetwise via a sub-toggle.
  type PickerId = AppState["picker"];

  let picker: PickerId = "stabilizer_state";
  let metric: Metric = "count";
  let niter = 1;

  // Per-routine textareas — kept independent so switching routines doesn't lose work.
  let stabilizerOnlyText = "";
  let cliffordStabilizersText = "";
  let cliffordDestabilizersText = "";
  // Clifford form has a "Tableau" / "From QASM" sub-mode (handled inside the form).
  let cliffordMode: "tableau" | "qasm" = "tableau";
  let cliffordQasmText = "";
  let adjacencyText = "";
  let codiagText = "";
  let pauliNetworkText = "";

  // CodiagForm state
  let codiagAlgo: "greedy" | "subsetwise" = "greedy";
  let codiagMetric: Metric = "count";
  let codiagNiter = 1;
  let codiagK = 3;

  // PauliNetworkForm state
  let pnMetric: Metric = "count";
  let pnNshuffles = 1;
  let pnPreserveOrder = false;
  let pnSkipSort = false;
  let pnFixClifford = false;

  // Sweep mode
  let sweepEnabled = false;
  let sweepRuns: SweepRun[] = [];
  let sweepProgress = "";
  const SWEEP_NITERS = [0, 1, 2, 5, 10, 20, 50];
  const SWEEP_NSHUFFLES = [1, 2, 5, 10, 20, 50];

  // Random gen
  let randomN = 4;

  let circuit: CircuitJSON | null = null;
  let lastInputPaulis: string[] | null = null;
  let lastRoutine: RoutineName | null = null;
  let error = "";
  let running = false;
  let copyLinkState: "" | "ok" | "err" = "";

  const pickers: { id: PickerId; label: string; description: string }[] = [
    {
      id: "clifford",
      label: "Clifford",
      description:
        "Synthesize an arbitrary Clifford operator from its tableau (N stabilizers + N destabilizers as Pauli strings) into a CNOT/H/S/√X circuit, optimizing for entangling-gate count or depth. Or paste a Clifford QASM 2.0 program and re-synthesize it.",
    },
    {
      id: "graph_state",
      label: "Graph state",
      description:
        "Synthesize a Clifford circuit that prepares a graph state |G⟩ from |0…0⟩, given the graph's adjacency matrix (symmetric, 0/1, zero diagonal).",
    },
    {
      id: "stabilizer_state",
      label: "Stabilizer state",
      description:
        "Synthesize a Clifford circuit that prepares a stabilizer state from |0…0⟩, given its N stabilizer generators as Pauli strings.",
    },
    {
      id: "codiag",
      label: "Codiagonalization",
      description:
        "Given a set of pairwise-commuting Pauli operators, produce a Clifford circuit that simultaneously diagonalizes them — mapping each input Pauli to a Z-only string.",
    },
    {
      id: "pauli_network",
      label: "Pauli network",
      description:
        "Given a sequence of Pauli rotations (commuting or not), produce a Clifford skeleton (a generalized parity network) into which single-qubit Z-rotations can be inserted to realize the original sequence. Used in Hamiltonian simulation, VQE, etc.",
    },
  ];

  $: activeDescription = pickers.find((r) => r.id === picker)?.description ?? "";
  // QASM mode bypasses the niter ladder (each run already does its own optimization).
  $: routineSupportsSweep = !(picker === "clifford" && cliffordMode === "qasm");

  // ---- URL permalinks ----------------------------------------------------

  function snapshotState(): AppState {
    return {
      picker,
      metric,
      niter,
      stabilizerOnlyText,
      cliffordStabilizersText,
      cliffordDestabilizersText,
      adjacencyText,
      codiagText,
      pauliNetworkText,
      codiagAlgo,
      codiagMetric,
      codiagNiter,
      codiagK,
      pnMetric,
      pnNshuffles,
      pnPreserveOrder,
      pnSkipSort,
      pnFixClifford,
    };
  }

  function applyState(s: Partial<AppState>): void {
    if (s.picker) picker = s.picker;
    if (s.metric) metric = s.metric;
    if (s.niter !== undefined) niter = s.niter;
    if (s.stabilizerOnlyText !== undefined) stabilizerOnlyText = s.stabilizerOnlyText;
    if (s.cliffordStabilizersText !== undefined) cliffordStabilizersText = s.cliffordStabilizersText;
    if (s.cliffordDestabilizersText !== undefined) cliffordDestabilizersText = s.cliffordDestabilizersText;
    if (s.adjacencyText !== undefined) adjacencyText = s.adjacencyText;
    if (s.codiagText !== undefined) codiagText = s.codiagText;
    if (s.pauliNetworkText !== undefined) pauliNetworkText = s.pauliNetworkText;
    if (s.codiagAlgo) codiagAlgo = s.codiagAlgo;
    if (s.codiagMetric) codiagMetric = s.codiagMetric;
    if (s.codiagNiter !== undefined) codiagNiter = s.codiagNiter;
    if (s.codiagK !== undefined) codiagK = s.codiagK;
    if (s.pnMetric) pnMetric = s.pnMetric;
    if (s.pnNshuffles !== undefined) pnNshuffles = s.pnNshuffles;
    if (s.pnPreserveOrder !== undefined) pnPreserveOrder = s.pnPreserveOrder;
    if (s.pnSkipSort !== undefined) pnSkipSort = s.pnSkipSort;
    if (s.pnFixClifford !== undefined) pnFixClifford = s.pnFixClifford;
  }

  onMount(() => {
    if (typeof location !== "undefined" && location.hash) {
      const decoded = decodeState(location.hash);
      if (Object.keys(decoded).length > 0) applyState(decoded);
    }
  });

  function pushPermalink(): void {
    const encoded = encodeState(snapshotState());
    history.replaceState(null, "", "#" + encoded);
  }

  async function copyLink(): Promise<void> {
    const encoded = encodeState(snapshotState());
    const url = `${location.origin}${location.pathname}#${encoded}`;
    try {
      await navigator.clipboard.writeText(url);
      copyLinkState = "ok";
    } catch {
      copyLinkState = "err";
    }
    setTimeout(() => (copyLinkState = ""), 2200);
  }

  // ---- Examples / random ------------------------------------------------

  function loadExample(): void {
    error = "";
    if (picker === "clifford") {
      cliffordStabilizersText = cliffordExampleStabilizers.join("\n");
      cliffordDestabilizersText = cliffordExampleDestabilizers.join("\n");
    } else if (picker === "graph_state") {
      adjacencyText = adjacencyToText(path4Adjacency);
    } else if (picker === "stabilizer_state") {
      stabilizerOnlyText = ghz5Stabilizers.join("\n");
    } else if (picker === "codiag") {
      codiagText = codiagExample.join("\n");
    } else {
      pauliNetworkText = pauliNetworkMedium.join("\n");
    }
  }

  function clampRandomN(): void {
    if (!Number.isFinite(randomN)) randomN = 4;
    randomN = Math.max(1, Math.min(12, Math.round(randomN)));
  }

  function randomFill(): void {
    error = "";
    clampRandomN();
    const n = randomN;
    if (picker === "clifford") {
      const t = randomCliffordTableau(n);
      cliffordStabilizersText = t.stabs.join("\n");
      cliffordDestabilizersText = t.destabs.join("\n");
      cliffordMode = "tableau";
    } else if (picker === "graph_state") {
      adjacencyText = adjacencyToText(randomAdjacency(n, 0.5));
    } else if (picker === "stabilizer_state") {
      stabilizerOnlyText = randomCommutingPauliSet(n, n).join("\n");
    } else if (picker === "codiag") {
      const count = Math.min(n, Math.max(2, n - 1));
      codiagText = randomCommutingPauliSet(n, count).join("\n");
    } else {
      pauliNetworkText = randomPauliRotationSequence(n, n + 2).join("\n");
    }
  }

  // ---- Run / sweep ------------------------------------------------------

  function clampNiter(): void {
    if (!Number.isFinite(niter)) {
      niter = 1;
      return;
    }
    niter = Math.max(0, Math.min(100, Math.round(niter)));
  }

  async function dispatchSingle(
    overrideNiter?: number,
    overrideShuffles?: number,
  ): Promise<{ result: CircuitJSON; routine: RoutineName; input: string[] | null }> {
    let result: CircuitJSON;
    let routineUsed: RoutineName;
    let inputUsed: string[] | null = null;

    if (picker === "clifford") {
      if (cliffordMode === "qasm") {
        result = await synthesize_clifford_from_qasm(cliffordQasmText, metric, overrideNiter ?? niter);
      } else {
        const stabs = parsePauliList(cliffordStabilizersText);
        const dests = parsePauliList(cliffordDestabilizersText);
        result = await synthesize_clifford(stabs, dests, metric, overrideNiter ?? niter);
      }
      routineUsed = "clifford";
    } else if (picker === "graph_state") {
      const adj = parseAdjacency(adjacencyText);
      result = await synthesize_graph_state(adj, metric, overrideNiter ?? niter);
      routineUsed = "graph_state";
    } else if (picker === "stabilizer_state") {
      const stabs = parsePauliList(stabilizerOnlyText);
      result = await synthesize_stabilizer_state(stabs, metric, overrideNiter ?? niter);
      routineUsed = "stabilizer_state";
    } else if (picker === "codiag") {
      const paulis = parsePauliList(codiagText);
      if (codiagAlgo === "greedy") {
        result = await synthesize_codiag(paulis, codiagMetric, overrideNiter ?? codiagNiter);
        routineUsed = "codiag";
      } else {
        result = await synthesize_codiag_subsetwise(paulis, codiagK);
        routineUsed = "codiag_subsetwise";
      }
      inputUsed = paulis;
    } else {
      const paulis = parsePauliList(pauliNetworkText);
      result = await synthesize_pauli_network(
        paulis,
        pnMetric,
        pnPreserveOrder,
        overrideShuffles ?? pnNshuffles,
        pnSkipSort,
        pnFixClifford,
      );
      routineUsed = "pauli_network";
      inputUsed = paulis;
    }
    return { result, routine: routineUsed, input: inputUsed };
  }

  async function run(): Promise<void> {
    error = "";
    circuit = null;
    sweepRuns = [];
    sweepProgress = "";
    running = true;
    try {
      clampNiter();

      if (sweepEnabled && routineSupportsSweep) {
        const isPN = picker === "pauli_network";
        const ladder = isPN ? SWEEP_NSHUFFLES : SWEEP_NITERS;
        const local: SweepRun[] = [];
        for (let i = 0; i < ladder.length; i++) {
          sweepProgress = `Running ${isPN ? "nshuffles" : "niter"}=${ladder[i]} (${i + 1}/${ladder.length})…`;
          const t0 = performance.now();
          const { result, routine, input } = isPN
            ? await dispatchSingle(undefined, ladder[i])
            : await dispatchSingle(ladder[i], undefined);
          const elapsedMs = performance.now() - t0;
          local.push({ niter: ladder[i], circuit: result, elapsedMs });
          sweepRuns = [...local];
          // Also reflect the latest run in the result-panel state for verify, etc.
          circuit = result;
          lastRoutine = routine;
          lastInputPaulis = input;
        }
        sweepProgress = "";
      } else {
        const { result, routine, input } = await dispatchSingle();
        circuit = result;
        lastRoutine = routine;
        lastInputPaulis = input;
      }
      pushPermalink();
    } catch (e) {
      const message = e instanceof Error ? e.message : String(e);
      if (message === "cancelled") {
        error = "";
      } else {
        error = message;
      }
      sweepProgress = "";
    } finally {
      running = false;
    }
  }

  function onCancel(): void {
    cancel();
  }
</script>

<main class="app">
  <header class="app-header">
    <h1>Rustiq Online</h1>
    <p>
      Browser-side quantum-circuit synthesis powered by
      <a href="https://github.com/smartiel/rustiq-core" target="_blank" rel="noopener noreferrer">
        <code>rustiq-core</code>
      </a>
      (<a href="https://crates.io/crates/rustiq-core" target="_blank" rel="noopener noreferrer">crates.io</a>),
      a Rust crate compiled to WebAssembly. All synthesis runs client-side — nothing
      leaves your browser.
    </p>
  </header>

  <section class="card">
    <h2>Routine</h2>
    <div class="routine-picker">
      {#each pickers as r (r.id)}
        <label class:active={picker === r.id}>
          <input
            type="radio"
            name="routine"
            value={r.id}
            bind:group={picker}
          />
          {r.label}
        </label>
      {/each}
    </div>
    {#if activeDescription}
      <p class="routine-description">{activeDescription}</p>
    {/if}
  </section>

  <section class="card">
    <h2>Inputs</h2>
    {#if picker === "clifford"}
      <CliffordForm
        bind:stabilizers={cliffordStabilizersText}
        bind:destabilizers={cliffordDestabilizersText}
        bind:mode={cliffordMode}
        bind:qasm={cliffordQasmText}
      />
    {:else if picker === "graph_state"}
      <GraphStateForm bind:adjacency={adjacencyText} />
    {:else if picker === "stabilizer_state"}
      <StabilizerStateForm bind:stabilizers={stabilizerOnlyText} />
    {:else if picker === "codiag"}
      <CodiagForm
        bind:paulis={codiagText}
        bind:algo={codiagAlgo}
        bind:metric={codiagMetric}
        bind:niter={codiagNiter}
        bind:k={codiagK}
      />
    {:else}
      <PauliNetworkForm
        bind:paulis={pauliNetworkText}
        bind:metric={pnMetric}
        bind:nshuffles={pnNshuffles}
        bind:preserve_order={pnPreserveOrder}
        bind:skip_sort={pnSkipSort}
        bind:fix_clifford={pnFixClifford}
      />
    {/if}

    {#if picker === "clifford" || picker === "graph_state" || picker === "stabilizer_state"}
      <div class="row">
        <div>
          <label>Metric</label>
          <div class="metric-toggle">
            <button
              type="button"
              class:active={metric === "count"}
              on:click={() => (metric = "count")}
            >count</button>
            <button
              type="button"
              class:active={metric === "depth"}
              on:click={() => (metric = "depth")}
            >depth</button>
          </div>
        </div>
        <div>
          <label for="niter">niter (0–100)</label>
          <input
            id="niter"
            type="number"
            min="0"
            max="100"
            step="1"
            bind:value={niter}
            disabled={sweepEnabled && routineSupportsSweep}
            on:blur={clampNiter}
          />
        </div>
      </div>
    {/if}

    {#if routineSupportsSweep}
      <div class="sweep-toggle">
        <label class="checkbox">
          <input type="checkbox" bind:checked={sweepEnabled} />
          <span>Sweep {picker === "pauli_network" ? "nshuffles" : "niter"}</span>
          <span class="hint" title="Run synthesis at several values and plot the count/depth tradeoff.">(?)</span>
        </label>
      </div>
    {/if}

    <div class="actions">
      <button class="primary" type="button" on:click={run} disabled={running}>
        {running ? (sweepProgress || "Running…") : "Run"}
      </button>
      {#if running}
        <button class="secondary" type="button" on:click={onCancel}>Cancel</button>
      {/if}
      <button class="ghost" type="button" on:click={loadExample}>
        Load example
      </button>
      <div class="random-group">
        <button class="ghost" type="button" on:click={randomFill}>Random</button>
        <span class="hint">n=</span>
        <input
          type="number"
          min="1"
          max="12"
          step="1"
          bind:value={randomN}
          on:blur={clampRandomN}
          class="random-n"
        />
      </div>
      <button class="ghost" type="button" on:click={copyLink}>
        {copyLinkState === "ok" ? "Link copied" : copyLinkState === "err" ? "Copy failed" : "Copy link"}
      </button>
    </div>
  </section>

  {#if error}
    <section class="card">
      <h2>Error</h2>
      <div class="error-panel">{error}</div>
    </section>
  {/if}

  {#if sweepRuns.length > 0}
    <section class="card">
      <h2>Sweep</h2>
      <SweepPanel runs={sweepRuns} xLabel={picker === "pauli_network" ? "nshuffles" : "niter"} />
    </section>
  {:else if circuit}
    <section class="card">
      <h2>Result</h2>
      <ResultPanel
        {circuit}
        lastInput={lastInputPaulis}
        routine={lastRoutine}
      />
    </section>
  {/if}

  <footer class="app-footer">
    Algorithms by
    <a href="https://github.com/smartiel/rustiq-core" target="_blank" rel="noopener noreferrer">rustiq-core</a>
    · compiled to WebAssembly via wasm-bindgen
  </footer>
</main>

<style>
  .sweep-toggle {
    margin-top: 10px;
  }
  .checkbox {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: var(--bg-soft-2);
    border: 1px solid var(--border);
    padding: 6px 12px;
    border-radius: 6px;
    cursor: pointer;
    text-transform: none;
    letter-spacing: normal;
    font-size: 13px;
    color: var(--fg);
    margin-bottom: 0;
  }
  .checkbox input[type="checkbox"] {
    accent-color: var(--accent);
  }
  .random-group {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .random-group .hint {
    color: var(--muted);
    font-size: 12px;
  }
  .random-n {
    width: 56px !important;
  }
  .hint {
    color: var(--muted);
    font-size: 12px;
    cursor: help;
  }
</style>

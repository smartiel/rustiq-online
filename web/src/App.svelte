<script lang="ts">
  import CliffordForm from "./components/CliffordForm.svelte";
  import GraphStateForm from "./components/GraphStateForm.svelte";
  import StabilizerStateForm from "./components/StabilizerStateForm.svelte";
  import CodiagForm from "./components/CodiagForm.svelte";
  import PauliNetworkForm from "./components/PauliNetworkForm.svelte";
  import ResultPanel from "./components/ResultPanel.svelte";

  import {
    synthesize_clifford,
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

  // Picker IDs: codiag-form covers both greedy and subsetwise via a sub-toggle.
  type PickerId = "clifford" | "graph_state" | "stabilizer_state" | "codiag" | "pauli_network";

  let picker: PickerId = "stabilizer_state";
  let metric: Metric = "count";
  let niter = 1;

  // Per-routine textareas — kept independent so switching routines doesn't lose work.
  let stabilizerOnlyText = "";
  let cliffordStabilizersText = "";
  let cliffordDestabilizersText = "";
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

  let circuit: CircuitJSON | null = null;
  let lastInputPaulis: string[] | null = null;
  let lastRoutine: RoutineName | null = null;
  let error = "";
  let running = false;

  const pickers: { id: PickerId; label: string; description: string }[] = [
    {
      id: "clifford",
      label: "Clifford",
      description:
        "Synthesize an arbitrary Clifford operator from its tableau (N stabilizers + N destabilizers as Pauli strings) into a CNOT/H/S/√X circuit, optimizing for entangling-gate count or depth.",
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

  function clampNiter(): void {
    if (!Number.isFinite(niter)) {
      niter = 1;
      return;
    }
    niter = Math.max(0, Math.min(100, Math.round(niter)));
  }

  async function run(): Promise<void> {
    error = "";
    circuit = null;
    running = true;
    try {
      clampNiter();
      let result: CircuitJSON;
      let routineUsed: RoutineName;
      let inputUsed: string[] | null = null;

      if (picker === "clifford") {
        const stabs = parsePauliList(cliffordStabilizersText);
        const dests = parsePauliList(cliffordDestabilizersText);
        result = await synthesize_clifford(stabs, dests, metric, niter);
        routineUsed = "clifford";
      } else if (picker === "graph_state") {
        const adj = parseAdjacency(adjacencyText);
        result = await synthesize_graph_state(adj, metric, niter);
        routineUsed = "graph_state";
      } else if (picker === "stabilizer_state") {
        const stabs = parsePauliList(stabilizerOnlyText);
        result = await synthesize_stabilizer_state(stabs, metric, niter);
        routineUsed = "stabilizer_state";
      } else if (picker === "codiag") {
        const paulis = parsePauliList(codiagText);
        if (codiagAlgo === "greedy") {
          result = await synthesize_codiag(paulis, codiagMetric, codiagNiter);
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
          pnNshuffles,
          pnSkipSort,
          pnFixClifford,
        );
        routineUsed = "pauli_network";
        inputUsed = paulis;
      }
      circuit = result;
      lastRoutine = routineUsed;
      lastInputPaulis = inputUsed;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      running = false;
    }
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
            on:blur={clampNiter}
          />
        </div>
      </div>
    {/if}

    <div class="actions">
      <button class="primary" type="button" on:click={run} disabled={running}>
        {running ? "Running…" : "Run"}
      </button>
      <button class="ghost" type="button" on:click={loadExample}>
        Load example
      </button>
    </div>
  </section>

  {#if error}
    <section class="card">
      <h2>Error</h2>
      <div class="error-panel">{error}</div>
    </section>
  {/if}

  {#if circuit}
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

<script lang="ts">
  import { readFileAsText } from "../lib/parse";
  import type { Metric } from "../lib/types";

  export let paulis: string;
  export let algo: "greedy" | "subsetwise" = "greedy";
  export let metric: Metric = "count";
  export let niter = 1;
  export let k = 3;

  async function onUpload(e: Event): Promise<void> {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    paulis = await readFileAsText(file);
    input.value = "";
  }

  function clampNiter(): void {
    if (!Number.isFinite(niter)) {
      niter = 1;
      return;
    }
    niter = Math.max(0, Math.min(100, Math.round(niter)));
  }

  function clampK(): void {
    if (!Number.isFinite(k)) {
      k = 3;
      return;
    }
    k = Math.max(1, Math.min(8, Math.round(k)));
  }
</script>

<div class="field">
  <label for="codiag-paulis">Paulis (one per line)</label>
  <textarea
    id="codiag-paulis"
    bind:value={paulis}
    placeholder={"XXX\nZXY\nYXZ"}
    spellcheck="false"
  ></textarea>
  <div class="file-row">
    <input
      type="file"
      accept=".txt,.json,text/plain,application/json"
      on:change={onUpload}
    />
  </div>
  <div class="hint">All operators must pairwise commute.</div>
</div>

<div class="row">
  <div>
    <label>Algorithm</label>
    <div class="metric-toggle">
      <button
        type="button"
        class:active={algo === "greedy"}
        on:click={() => (algo = "greedy")}
      >Greedy</button>
      <button
        type="button"
        class:active={algo === "subsetwise"}
        on:click={() => (algo = "subsetwise")}
      >Subsetwise</button>
    </div>
  </div>
</div>

{#if algo === "greedy"}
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
      <label for="codiag-niter">niter (0–100)</label>
      <input
        id="codiag-niter"
        type="number"
        min="0"
        max="100"
        step="1"
        bind:value={niter}
        on:blur={clampNiter}
      />
    </div>
  </div>
{:else}
  <div class="row">
    <div>
      <label for="codiag-k">k (1–8)</label>
      <input
        id="codiag-k"
        type="number"
        min="1"
        max="8"
        step="1"
        bind:value={k}
        on:blur={clampK}
      />
    </div>
  </div>
{/if}

<style>
  .hint {
    color: var(--muted);
    font-size: 12px;
    margin-top: 6px;
  }
</style>

<script lang="ts">
  import { readFileAsText } from "../lib/parse";
  import type { Metric } from "../lib/types";

  export let paulis: string;
  export let metric: Metric = "count";
  export let nshuffles = 1;
  export let preserve_order = false;
  export let skip_sort = false;
  export let fix_clifford = false;

  async function onUpload(e: Event): Promise<void> {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    paulis = await readFileAsText(file);
    input.value = "";
  }

  function clampShuffles(): void {
    if (!Number.isFinite(nshuffles)) {
      nshuffles = 1;
      return;
    }
    nshuffles = Math.max(1, Math.min(50, Math.round(nshuffles)));
  }
</script>

<div class="field">
  <label for="pn-paulis">Pauli rotation sequence (one per line)</label>
  <textarea
    id="pn-paulis"
    bind:value={paulis}
    placeholder={"XX\nZZ\nYY"}
    spellcheck="false"
  ></textarea>
  <div class="file-row">
    <input
      type="file"
      accept=".txt,.json,text/plain,application/json"
      on:change={onUpload}
    />
  </div>
</div>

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
    <label for="pn-nshuffles">nshuffles (1–50)</label>
    <input
      id="pn-nshuffles"
      type="number"
      min="1"
      max="50"
      step="1"
      bind:value={nshuffles}
      on:blur={clampShuffles}
    />
  </div>
</div>

<div class="checkboxes">
  <label class="checkbox">
    <input type="checkbox" bind:checked={preserve_order} />
    <span>preserve_order</span>
    <span class="hint" title="When set, the rotations are implemented in the given order; otherwise the synthesizer is free to relax it.">(?)</span>
  </label>
  <label class="checkbox">
    <input type="checkbox" bind:checked={skip_sort} />
    <span>skip_sort</span>
    <span class="hint" title="Skip the initial sort attempt that tries to find a better rotation ordering before synthesis.">(?)</span>
  </label>
  <label class="checkbox">
    <input type="checkbox" bind:checked={fix_clifford} />
    <span>fix_clifford</span>
    <span class="hint" title="Restore the trailing Clifford frame back to the identity at the end of the network.">(?)</span>
  </label>
</div>

<style>
  .checkboxes {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
    margin-top: 12px;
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
  .hint {
    color: var(--muted);
    font-size: 12px;
    cursor: help;
  }
</style>

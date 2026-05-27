<script lang="ts">
  import { readFileAsText } from "../lib/parse";

  // Existing tableau-mode bindings.
  export let stabilizers: string;
  export let destabilizers: string;

  // New: input mode + QASM source. `mode` decides which of the two synthesis
  // entry points App.svelte invokes — see App.svelte's clifford branch.
  export let mode: "tableau" | "qasm" = "tableau";
  export let qasm = "";

  const BELL_QASM =
    'OPENQASM 2.0;\n' +
    'include "qelib1.inc";\n' +
    'qreg q[2];\n' +
    'h q[0];\n' +
    'cx q[0],q[1];\n';

  async function onUpload(
    e: Event,
    target: "stab" | "dest",
  ): Promise<void> {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    const text = await readFileAsText(file);
    if (target === "stab") stabilizers = text;
    else destabilizers = text;
    input.value = "";
  }

  async function onQasmUpload(e: Event): Promise<void> {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    qasm = await readFileAsText(file);
    input.value = "";
  }

  function loadQasmExample(): void {
    qasm = BELL_QASM;
  }
</script>

<div class="row">
  <div>
    <label>Input mode</label>
    <div class="metric-toggle">
      <button
        type="button"
        class:active={mode === "tableau"}
        on:click={() => (mode = "tableau")}
      >Tableau</button>
      <button
        type="button"
        class:active={mode === "qasm"}
        on:click={() => (mode = "qasm")}
      >From QASM</button>
    </div>
  </div>
</div>

{#if mode === "tableau"}
  <div class="field">
    <label for="stab">Stabilizers (one Pauli per line)</label>
    <textarea
      id="stab"
      bind:value={stabilizers}
      placeholder={"XI\nIX"}
      spellcheck="false"
    ></textarea>
    <div class="file-row">
      <input
        type="file"
        accept=".txt,.json,text/plain,application/json"
        on:change={(e) => onUpload(e, "stab")}
      />
    </div>
  </div>

  <div class="field">
    <label for="dest">Destabilizers (one Pauli per line)</label>
    <textarea
      id="dest"
      bind:value={destabilizers}
      placeholder={"ZI\nIZ"}
      spellcheck="false"
    ></textarea>
    <div class="file-row">
      <input
        type="file"
        accept=".txt,.json,text/plain,application/json"
        on:change={(e) => onUpload(e, "dest")}
      />
    </div>
  </div>
{:else}
  <div class="field">
    <label for="qasm-src">QASM 2.0 source</label>
    <textarea
      id="qasm-src"
      class="qasm-input"
      bind:value={qasm}
      placeholder={BELL_QASM}
      spellcheck="false"
    ></textarea>
    <div class="file-row">
      <input
        type="file"
        accept=".qasm,.txt,text/plain"
        on:change={onQasmUpload}
      />
      <button type="button" class="ghost" on:click={loadQasmExample}>
        Load QASM example
      </button>
    </div>
    <div class="hint">
      Only Clifford-set gates are supported (cx, cz, h, s, sdg, sx, sxdg, x, y, z, id).
      Other gates will error.
    </div>
  </div>
{/if}

<style>
  .qasm-input {
    font-family: var(--font-mono, ui-monospace, SFMono-Regular, Menlo, Consolas, monospace);
    min-height: 220px;
  }
  .hint {
    color: var(--muted);
    font-size: 12px;
    margin-top: 6px;
  }
  .file-row {
    display: flex;
    gap: 8px;
    align-items: center;
  }
</style>

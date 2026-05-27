<script lang="ts">
  import type { CircuitJSON, RoutineName, VerifyResult } from "../lib/types";
  import { circuitToQasm2 } from "../lib/qasm";
  import { verify_pauli_network } from "../lib/rustiq";
  import CircuitSvg from "./CircuitSvg.svelte";

  export let circuit: CircuitJSON;
  export let lastInput: string[] | null = null;
  export let routine: RoutineName | null = null;

  let copyState: "" | "ok" | "err" = "";
  let copyMsg = "";

  let verifying = false;
  let verifyResult: VerifyResult | null = null;
  let verifyError = "";

  $: qasm = circuitToQasm2(circuit);
  $: canVerify = routine === "pauli_network" && lastInput != null;

  // Reset stale verification when the upstream circuit changes.
  $: if (circuit) {
    verifyResult = null;
    verifyError = "";
  }

  async function copyQasm(): Promise<void> {
    try {
      await navigator.clipboard.writeText(qasm);
      copyState = "ok";
      copyMsg = "Copied to clipboard";
    } catch (e) {
      copyState = "err";
      copyMsg = e instanceof Error ? e.message : "Clipboard write failed";
    }
    setTimeout(() => {
      copyState = "";
      copyMsg = "";
    }, 2500);
  }

  async function runVerify(): Promise<void> {
    if (!lastInput) return;
    verifyError = "";
    verifyResult = null;
    verifying = true;
    try {
      verifyResult = await verify_pauli_network(lastInput, circuit);
    } catch (e) {
      verifyError = e instanceof Error ? e.message : String(e);
    } finally {
      verifying = false;
    }
  }
</script>

<div class="summary">
  <div>
    <span class="label">qubits</span>
    <span class="value">{circuit.n_qubits}</span>
  </div>
  <div>
    <span class="label">total gates</span>
    <span class="value">{circuit.metrics.total_count}</span>
  </div>
  <div>
    <span class="label">entangling count</span>
    <span class="value">{circuit.metrics.entangling_count}</span>
  </div>
  <div>
    <span class="label">entangling depth</span>
    <span class="value">{circuit.metrics.entangling_depth}</span>
  </div>
</div>

<CircuitSvg {circuit} />

{#if canVerify}
  <div class="verify-row">
    <button class="secondary" type="button" on:click={runVerify} disabled={verifying}>
      {verifying ? "Verifying…" : "Verify"}
    </button>
    {#if verifyResult}
      {#if verifyResult.ok}
        <span class="ok">✓ {verifyResult.message || "Circuit implements the Pauli network."}</span>
      {:else}
        <span class="bad">✗ {verifyResult.message || "Verification failed."}</span>
      {/if}
    {:else if verifyError}
      <span class="bad">✗ {verifyError}</span>
    {/if}
  </div>
{/if}

<details style="margin-top: 16px">
<summary style="cursor: pointer; color: var(--muted)">Gate listing ({circuit.gates.length})</summary>
<table class="gates">
  <thead>
    <tr>
      <th style="width: 50px">#</th>
      <th style="width: 90px">gate</th>
      <th>qubits</th>
    </tr>
  </thead>
  <tbody>
    {#each circuit.gates as gate, i (i)}
      <tr>
        <td>{i}</td>
        <td>{gate.name}</td>
        <td>{gate.qubits.join(", ")}</td>
      </tr>
    {/each}
  </tbody>
</table>
</details>

<div class="copy-row">
  <button class="secondary" type="button" on:click={copyQasm}>
    Copy as OpenQASM 2.0
  </button>
  {#if copyState === "ok"}
    <span class="ok">{copyMsg}</span>
  {:else if copyState === "err"}
    <span style="color: var(--bad)">{copyMsg}</span>
  {/if}
</div>

<details style="margin-top: 12px">
  <summary style="cursor: pointer; color: var(--muted)">Preview QASM</summary>
  <pre class="qasm-block">{qasm}</pre>
</details>

<style>
  .verify-row {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 12px;
    flex-wrap: wrap;
  }
  .verify-row .ok {
    color: var(--good);
    font-size: 13px;
  }
  .verify-row .bad {
    color: var(--bad);
    font-size: 13px;
    font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  }
</style>

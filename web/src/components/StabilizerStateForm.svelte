<script lang="ts">
  import { readFileAsText } from "../lib/parse";

  export let stabilizers: string;

  async function onUpload(e: Event): Promise<void> {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    stabilizers = await readFileAsText(file);
    input.value = "";
  }
</script>

<div class="field">
  <label for="stab-only">Stabilizers (one Pauli per line)</label>
  <textarea
    id="stab-only"
    bind:value={stabilizers}
    placeholder={"XXXXX\nZZIII\nIZZII\nIIZZI\nIIIZZ"}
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

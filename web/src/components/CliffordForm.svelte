<script lang="ts">
  import { readFileAsText } from "../lib/parse";

  export let stabilizers: string;
  export let destabilizers: string;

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
</script>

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

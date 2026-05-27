<script lang="ts">
  import { readFileAsText } from "../lib/parse";

  export let adjacency: string;

  async function onUpload(e: Event): Promise<void> {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    adjacency = await readFileAsText(file);
    input.value = "";
  }
</script>

<div class="field">
  <label for="adj">Adjacency matrix (JSON `number[][]` or whitespace rows)</label>
  <textarea
    id="adj"
    bind:value={adjacency}
    placeholder={"[[0,1,0,0],[1,0,1,0],[0,1,0,1],[0,0,1,0]]\n# or:\n# 0 1 0 0\n# 1 0 1 0"}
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

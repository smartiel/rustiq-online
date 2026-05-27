<script lang="ts">
  import type { CircuitJSON, Gate, GateName } from "../lib/types";

  export let circuit: CircuitJSON;

  type LayeredGate = Gate & { layer: number };

  // Greedy time-slicing: each gate occupies the column range [min(q),max(q)],
  // so two-qubit gates push other gates that touch any wire in that range
  // to a later layer. Yields the densest layout that has no overlap and no
  // crossing connectors over occupied wires.
  function layerize(c: CircuitJSON): { layers: LayeredGate[][]; nLayers: number } {
    if (c.n_qubits === 0 || c.gates.length === 0) {
      return { layers: [], nLayers: 0 };
    }
    const occupiedUntil = new Array<number>(c.n_qubits).fill(-1);
    const layers: LayeredGate[][] = [];
    for (const gate of c.gates) {
      const qMin = Math.min(...gate.qubits);
      const qMax = Math.max(...gate.qubits);
      let layer = 0;
      for (let q = qMin; q <= qMax; q++) {
        if (occupiedUntil[q] + 1 > layer) layer = occupiedUntil[q] + 1;
      }
      if (!layers[layer]) layers[layer] = [];
      layers[layer].push({ ...gate, layer });
      for (let q = qMin; q <= qMax; q++) occupiedUntil[q] = layer;
    }
    return { layers, nLayers: layers.length };
  }

  // Geometry constants (px).
  const LEFT_LABEL_W = 36;
  const PAD_X = 14;
  const PAD_Y = 16;
  const COL_W = 44;
  const ROW_H = 44;
  const GATE_W = 30;
  const GATE_H = 26;

  // Theme — kept inline as attributes so the downloaded SVG renders identically
  // when opened standalone.
  const C_BG = "#1e1e2e";
  const C_WIRE = "#cdd6f4";
  const C_LABEL = "#cdd6f4";
  const C_GATE_FILL = "#fab387";
  const C_GATE_TEXT = "#1e1e2e";
  const C_CTRL = "#cdd6f4";
  const C_CONN = "#cdd6f4";

  $: layered = layerize(circuit);
  $: nLayers = Math.max(layered.nLayers, 1);
  $: width = LEFT_LABEL_W + PAD_X * 2 + nLayers * COL_W;
  $: height = PAD_Y * 2 + Math.max(circuit.n_qubits, 1) * ROW_H;

  function colX(layer: number): number {
    return LEFT_LABEL_W + PAD_X + layer * COL_W + COL_W / 2;
  }
  function rowY(qubit: number): number {
    return PAD_Y + qubit * ROW_H + ROW_H / 2;
  }
  function label(name: GateName): string {
    switch (name) {
      case "Sd": return "S†";
      case "SqrtX": return "√X";
      case "SqrtXd": return "√X†";
      default: return name;
    }
  }

  let svgEl: SVGSVGElement;

  function downloadSvg(): void {
    if (!svgEl) return;
    const clone = svgEl.cloneNode(true) as SVGSVGElement;
    clone.setAttribute("xmlns", "http://www.w3.org/2000/svg");
    clone.setAttribute("xmlns:xlink", "http://www.w3.org/1999/xlink");
    const xml = '<?xml version="1.0" encoding="UTF-8" standalone="no"?>\n' + clone.outerHTML;
    const blob = new Blob([xml], { type: "image/svg+xml;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "circuit.svg";
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
  }

  $: flat = layered.layers.flatMap((l) => l ?? []);
</script>

<div class="svg-wrap">
  <svg
    bind:this={svgEl}
    xmlns="http://www.w3.org/2000/svg"
    viewBox="0 0 {width} {height}"
    width={width}
    height={height}
    role="img"
    aria-label="Quantum circuit diagram with {circuit.n_qubits} qubits and {circuit.gates.length} gates"
  >
    <rect x="0" y="0" width={width} height={height} fill={C_BG} />

    {#each Array(circuit.n_qubits) as _, q (q)}
      <line
        x1={LEFT_LABEL_W}
        y1={rowY(q)}
        x2={width - PAD_X}
        y2={rowY(q)}
        stroke={C_WIRE}
        stroke-width="1.2"
      />
      <text
        x={LEFT_LABEL_W - 6}
        y={rowY(q)}
        text-anchor="end"
        dominant-baseline="central"
        fill={C_LABEL}
        font-family="ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
        font-size="12"
      >q{q}</text>
    {/each}

    {#each flat as g, i (i)}
      {#if g.name === "CNOT"}
        {@const cx = colX(g.layer)}
        {@const cy = rowY(g.qubits[0])}
        {@const ty = rowY(g.qubits[1])}
        <line x1={cx} y1={cy} x2={cx} y2={ty} stroke={C_CONN} stroke-width="1.5" />
        <circle cx={cx} cy={cy} r="4.5" fill={C_CTRL} />
        <circle cx={cx} cy={ty} r="10" fill={C_BG} stroke={C_CONN} stroke-width="1.5" />
        <line x1={cx - 10} y1={ty} x2={cx + 10} y2={ty} stroke={C_CONN} stroke-width="1.5" />
        <line x1={cx} y1={ty - 10} x2={cx} y2={ty + 10} stroke={C_CONN} stroke-width="1.5" />
      {:else if g.name === "CZ"}
        {@const cx = colX(g.layer)}
        {@const y1 = rowY(g.qubits[0])}
        {@const y2 = rowY(g.qubits[1])}
        <line x1={cx} y1={y1} x2={cx} y2={y2} stroke={C_CONN} stroke-width="1.5" />
        <circle cx={cx} cy={y1} r="4.5" fill={C_CTRL} />
        <circle cx={cx} cy={y2} r="4.5" fill={C_CTRL} />
      {:else}
        {@const cx = colX(g.layer)}
        {@const cy = rowY(g.qubits[0])}
        <rect
          x={cx - GATE_W / 2}
          y={cy - GATE_H / 2}
          width={GATE_W}
          height={GATE_H}
          rx="3"
          ry="3"
          fill={C_GATE_FILL}
        />
        <text
          x={cx}
          y={cy}
          text-anchor="middle"
          dominant-baseline="central"
          fill={C_GATE_TEXT}
          font-family="ui-sans-serif, system-ui, -apple-system, Segoe UI, Roboto, sans-serif"
          font-size="13"
          font-weight="600"
        >{label(g.name)}</text>
      {/if}
    {/each}
  </svg>
</div>

<div class="svg-actions">
  <button class="ghost" type="button" on:click={downloadSvg}>Download SVG</button>
  <span class="hint">{nLayers} layer{nLayers === 1 ? "" : "s"} · {circuit.gates.length} gate{circuit.gates.length === 1 ? "" : "s"}</span>
</div>

<style>
  .svg-wrap {
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg-soft-2);
    overflow-x: auto;
    overflow-y: hidden;
    padding: 6px;
  }
  .svg-wrap :global(svg) {
    display: block;
    /* Allow circuits wider than the panel: keep intrinsic width and scroll. */
    max-width: none;
  }
  .svg-actions {
    display: flex;
    gap: 12px;
    align-items: center;
    margin-top: 8px;
  }
  .svg-actions .hint {
    color: var(--muted);
    font-size: 12px;
    font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  }
</style>

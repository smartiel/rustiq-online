<script lang="ts">
  import type { CircuitJSON } from "../lib/types";
  import CircuitSvg from "./CircuitSvg.svelte";

  export interface SweepRun {
    niter: number;
    circuit: CircuitJSON;
    elapsedMs: number;
  }

  export let runs: SweepRun[] = [];
  export let xLabel: string = "niter";

  let selectedIdx = -1;

  // Pareto-best: lowest entangling_count, tie-break lowest depth, then time.
  function paretoIdx(rs: SweepRun[]): number {
    if (rs.length === 0) return -1;
    let best = 0;
    for (let i = 1; i < rs.length; i++) {
      const a = rs[i].circuit.metrics;
      const b = rs[best].circuit.metrics;
      if (
        a.entangling_count < b.entangling_count ||
        (a.entangling_count === b.entangling_count && a.entangling_depth < b.entangling_depth) ||
        (a.entangling_count === b.entangling_count && a.entangling_depth === b.entangling_depth && rs[i].elapsedMs < rs[best].elapsedMs)
      ) {
        best = i;
      }
    }
    return best;
  }

  $: pIdx = paretoIdx(runs);
  $: shownIdx = selectedIdx >= 0 && selectedIdx < runs.length ? selectedIdx : pIdx;
  $: shownCircuit = shownIdx >= 0 ? runs[shownIdx].circuit : null;

  // SVG plot geometry
  const W = 480;
  const H = 220;
  const ML = 50; // left margin (y-axis labels)
  const MR = 16;
  const MT = 16;
  const MB = 36;
  const PLOT_W = W - ML - MR;
  const PLOT_H = H - MT - MB;

  $: niters = runs.map((r) => r.niter);
  $: counts = runs.map((r) => r.circuit.metrics.entangling_count);
  $: depths = runs.map((r) => r.circuit.metrics.entangling_depth);
  $: yMax = Math.max(1, ...counts, ...depths);

  function xPos(i: number): number {
    if (runs.length === 1) return ML + PLOT_W / 2;
    return ML + (i / (runs.length - 1)) * PLOT_W;
  }
  function yPos(value: number): number {
    return MT + PLOT_H - (value / yMax) * PLOT_H;
  }
</script>

{#if runs.length > 0}
  <div class="sweep-panel">
    <h3 class="sweep-title">Sweep results</h3>

    <div class="plot-wrap">
      <svg viewBox="0 0 {W} {H}" width={W} height={H} role="img" aria-label="niter sweep plot">
        <!-- Plot background -->
        <rect x={ML} y={MT} width={PLOT_W} height={PLOT_H} fill="#232334" stroke="#45475a" />

        <!-- Y axis ticks -->
        {#each [0, 0.5, 1] as f}
          {@const y = MT + PLOT_H - f * PLOT_H}
          <line x1={ML} y1={y} x2={ML + PLOT_W} y2={y} stroke="#45475a" stroke-dasharray="2 3" />
          <text x={ML - 6} y={y} text-anchor="end" dominant-baseline="central" fill="#9399b2" font-size="10" font-family="ui-monospace, monospace">
            {Math.round(f * yMax)}
          </text>
        {/each}

        <!-- X axis tick labels -->
        {#each runs as run, i (i)}
          <text x={xPos(i)} y={MT + PLOT_H + 14} text-anchor="middle" fill="#9399b2" font-size="10" font-family="ui-monospace, monospace">
            {run.niter}
          </text>
        {/each}
        <text x={ML + PLOT_W / 2} y={MT + PLOT_H + 30} text-anchor="middle" fill="#cdd6f4" font-size="11">
          {xLabel}
        </text>

        <!-- Counts polyline -->
        {#if runs.length > 1}
          <polyline
            points={runs.map((_, i) => `${xPos(i)},${yPos(counts[i])}`).join(" ")}
            fill="none"
            stroke="#fab387"
            stroke-width="1.5"
          />
          <polyline
            points={runs.map((_, i) => `${xPos(i)},${yPos(depths[i])}`).join(" ")}
            fill="none"
            stroke="#94e2d5"
            stroke-width="1.5"
            stroke-dasharray="4 3"
          />
        {/if}

        <!-- Points -->
        {#each runs as run, i (i)}
          {@const isPareto = i === pIdx}
          {@const isShown = i === shownIdx}
          <g
            class="point-group"
            on:click={() => (selectedIdx = i)}
            on:keydown={(e) => { if (e.key === "Enter" || e.key === " ") selectedIdx = i; }}
            role="button"
            tabindex="0"
            aria-label="Select run {i + 1}"
          >
            <title>{xLabel}={run.niter} · count={counts[i]} · depth={depths[i]} · {run.elapsedMs.toFixed(0)} ms</title>
            <circle
              cx={xPos(i)}
              cy={yPos(counts[i])}
              r={isShown ? 6 : 4}
              fill="#fab387"
              stroke={isPareto ? "#a6e3a1" : isShown ? "#ffffff" : "none"}
              stroke-width="2"
            />
            <circle
              cx={xPos(i)}
              cy={yPos(depths[i])}
              r={isShown ? 5 : 3.5}
              fill="#94e2d5"
              stroke={isShown ? "#ffffff" : "none"}
              stroke-width="1.5"
            />
          </g>
        {/each}

        <!-- Legend -->
        <g transform="translate({ML + 8},{MT + 8})">
          <circle cx="6" cy="6" r="4" fill="#fab387" />
          <text x="16" y="6" dominant-baseline="central" fill="#cdd6f4" font-size="11">entangling count</text>
          <circle cx="6" cy="22" r="4" fill="#94e2d5" />
          <text x="16" y="22" dominant-baseline="central" fill="#cdd6f4" font-size="11">entangling depth</text>
        </g>
      </svg>
    </div>

    <table class="sweep-table">
      <thead>
        <tr>
          <th>{xLabel}</th>
          <th>count</th>
          <th>depth</th>
          <th>total</th>
          <th>ms</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        {#each runs as run, i (i)}
          <tr class:active={i === shownIdx}>
            <td>{run.niter}</td>
            <td>{run.circuit.metrics.entangling_count}</td>
            <td>{run.circuit.metrics.entangling_depth}</td>
            <td>{run.circuit.metrics.total_count}</td>
            <td>{run.elapsedMs.toFixed(0)}</td>
            <td>
              <button class="ghost" type="button" on:click={() => (selectedIdx = i)}>
                {i === shownIdx ? "shown" : "show"}
              </button>
              {#if i === pIdx}<span class="pareto-tag">pareto</span>{/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>

    {#if shownCircuit}
      <div class="shown-circuit">
        <div class="shown-circuit-label">
          Showing circuit at {xLabel}={runs[shownIdx].niter} ({runs[shownIdx].elapsedMs.toFixed(0)} ms)
        </div>
        <CircuitSvg circuit={shownCircuit} />
      </div>
    {/if}
  </div>
{/if}

<style>
  .sweep-panel {
    margin-top: 12px;
  }
  .sweep-title {
    margin: 0 0 8px;
    font-size: 13px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted);
  }
  .plot-wrap {
    background: var(--bg-soft-2);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 6px;
    overflow-x: auto;
  }
  .plot-wrap :global(.point-group) { cursor: pointer; }
  .sweep-table {
    width: 100%;
    border-collapse: collapse;
    font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    font-size: 12px;
    margin-top: 10px;
  }
  .sweep-table th,
  .sweep-table td {
    text-align: left;
    padding: 4px 8px;
    border-bottom: 1px solid var(--border);
  }
  .sweep-table th {
    color: var(--muted);
    font-weight: 500;
    text-transform: uppercase;
    font-size: 10px;
    letter-spacing: 0.06em;
  }
  .sweep-table tr.active td {
    background: rgba(250, 179, 135, 0.08);
  }
  .pareto-tag {
    display: inline-block;
    margin-left: 6px;
    padding: 1px 6px;
    border-radius: 3px;
    background: var(--good);
    color: var(--bg);
    font-size: 10px;
    font-weight: 600;
    text-transform: uppercase;
  }
  .shown-circuit {
    margin-top: 14px;
  }
  .shown-circuit-label {
    color: var(--muted);
    font-size: 12px;
    margin-bottom: 6px;
    font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  }
</style>

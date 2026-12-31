<script lang="ts">
  import { setThicknessProfile, type Tool } from '../lib/api';
  import { formatDepths } from '../lib/stations';

  let { tool, onsaved }: { tool: Tool; onsaved: (tool: Tool) => void } = $props();

  // Stations are stored in mm along an axis and typed as percent of the outline's length.
  function extent(deg: number) {
    const a = (deg * Math.PI) / 180;
    const us = tool.outline.map((p) => p.x * Math.cos(a) + p.y * Math.sin(a));
    return { lo: Math.min(...us), span: Math.max(...us) - Math.min(...us) || 1 };
  }

  /** The axis the stations run along, degrees: the stored one, else the outline's longer side. */
  let axis = $state(90);
  let rows = $state<{ at: number; mm: number }[]>([]);
  let step = $state(0.1);
  let note = $state('');

  // Another tool (or a saved profile coming back) refills the form.
  $effect(() => {
    const deg =
      tool.stations.length > 0 && tool.profile_axis_deg != null
        ? tool.profile_axis_deg
        : extent(90).span >= extent(0).span
          ? 90
          : 0;
    const { lo, span } = extent(deg);
    axis = deg;
    rows = tool.stations.map((s) => ({
      at: Math.round(((s.u - lo) / span) * 100),
      mm: s.thickness_mm,
    }));
    step = tool.profile_step_mm ?? 0.1;
  });

  async function save() {
    if (rows.some((r) => !(r.mm > 0) || !(r.at >= 0 && r.at <= 100))) {
      note = 'each station takes a position from 0 to 100 and a thickness above 0';
      return;
    }
    const { lo, span } = extent(axis);
    const stations = rows.map((r) => ({
      u: lo + (r.at / 100) * span,
      thickness_mm: r.mm,
    }));
    try {
      // keep what the photos said; the underside only while it still has one value a station
      const shape = tool.profile_shape;
      const kept = shape && { cross: shape.cross, under: shape.under.length === stations.length ? shape.under : [] };
      const res = await setThicknessProfile(tool.id, stations, step || 0.1, axis || 0, kept ?? undefined);
      note = res.depths.length > 0 ? `cuts ${formatDepths(res.depths)}` : 'profile removed';
      onsaved(res.tool);
    } catch (e) {
      note = e instanceof Error ? e.message : String(e);
    }
  }
</script>

<details class="adv">
  <summary class="advanced">Edit stations</summary>
  <p class="muted">
    A station is the tool's thickness at one place along the direction below: at 90°, 0 % is the
    top end; at 0°, the left end.
  </p>
  {#each rows as r, i (i)}
    <div class="row">
      <label>At (%) <input type="number" min="0" max="100" bind:value={r.at} data-testid="station-at" /></label>
      <label>Thickness (mm) <input type="number" min="0.1" step="0.1" bind:value={r.mm} data-testid="station-mm" /></label>
      <button type="button" class="ghost" onclick={() => rows.splice(i, 1)}>Remove</button>
    </div>
  {/each}
  <div class="row">
    <button type="button" onclick={() => rows.push({ at: rows.length ? 100 : 0, mm: tool.thickness_mm ?? 10 })} data-testid="station-add">
      + Add station
    </button>
    <label>Direction (°) <input type="number" step="1" bind:value={axis} data-testid="station-axis" /></label>
    <label>Depth step (mm) <input type="number" min="0.1" step="0.1" bind:value={step} data-testid="station-step" /></label>
    <button type="button" onclick={save} data-testid="station-save">Save profile</button>
  </div>
  {#if note}<p class="muted" role="status" data-testid="station-note">{note}</p>{/if}
</details>

<style>
  .adv {
    font-size: var(--text-xs);
  }
  summary {
    cursor: pointer;
    color: var(--muted);
  }
  .muted {
    color: var(--muted);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-2);
    margin-bottom: var(--space-2);
  }
  label {
    margin: 0;
    font-size: var(--text-xs);
  }
  input {
    display: block;
    width: 6rem;
  }
</style>

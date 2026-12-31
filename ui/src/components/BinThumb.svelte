<script lang="ts">
  import type { SavedBin, Tool } from '../lib/api';
  import { realId } from '../lib/api';
  import { cutFootprint } from '../lib/holeShape';
  import { cutOnPlane, gridMm, placedPoints, placementFrame } from '../lib/layout';
  import { ringPath } from '../lib/trace';

  /** A saved bin from above, drawn from its stored layout: pockets, finger holes and labels. */
  let { bin, tools }: { bin: SavedBin; tools: Tool[] } = $props();

  const size = $derived(gridMm({ x: bin.grid_x, y: bin.grid_y }));
  const shapes = $derived.by(() => {
    const pockets: string[] = [];
    const holes = (bin.channels ?? []).map((c) => ringPath(cutFootprint(c)));
    for (const p of bin.placements) {
      const tool = tools.find((t) => t.id === realId(p.tool_id));
      if (!tool?.outline.length) continue;
      pockets.push(ringPath(placedPoints(tool.outline, p)));
      const frame = placementFrame(tool.outline, p);
      holes.push(...(tool.finger_holes ?? []).map((c) => ringPath(cutFootprint(cutOnPlane(c, frame)))));
    }
    return { pockets, holes };
  });
</script>

<svg viewBox="-2 -2 {size.width + 4} {size.height + 4}" role="img" aria-label="Bin preview">
  <rect class="floor" width={size.width} height={size.height} rx="4" />
  {#each shapes.holes as d, i (i)}
    <path {d} class="hole" />
  {/each}
  {#each shapes.pockets as d, i (i)}
    <path {d} class="pocket" />
  {/each}
  {#each bin.labels ?? [] as l, i (i)}
    <text
      x={l.x_mm}
      y={l.y_mm}
      font-size={l.size_mm}
      text-anchor="middle"
      dominant-baseline="central"
      transform="rotate({l.rotation_deg} {l.x_mm} {l.y_mm})">{l.text}</text
    >
  {/each}
</svg>

<style>
  svg {
    width: 100%;
    height: 100%;
    display: block;
  }
  .floor {
    fill: var(--elevated);
    stroke: var(--line-2);
    vector-effect: non-scaling-stroke;
  }
  .pocket {
    fill: var(--accent-muted);
    stroke: var(--accent);
    vector-effect: non-scaling-stroke;
  }
  .hole {
    fill: var(--accent-muted);
    stroke: var(--line-2);
    vector-effect: non-scaling-stroke;
  }
  text {
    fill: var(--text);
    font-weight: 700;
  }
</style>

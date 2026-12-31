<script lang="ts">
  import type { Point } from '../lib/api';
  import { outlineViewBox } from '../lib/outline';
  import { ringPath } from '../lib/trace';

  /** A tool outline as a filled-and-stroked shape, fitted to its own bounding box. `strokePx`
   *  pins the stroke to that many screen pixels (a thumbnail), instead of scaling with the
   *  outline — a 200 mm outline in a 36 px box would otherwise stroke at a third of a pixel. */
  let {
    points,
    stroke = 'var(--accent)',
    fill = 'var(--accent-muted)',
    empty = 'no outline',
    strokePx,
    boxed = false,
  }: {
    points: Point[];
    stroke?: string;
    fill?: string;
    empty?: string;
    strokePx?: number;
    /** Draw the shape's upright bounding box round it. */
    boxed?: boolean;
  } = $props();

  // The viewBox the shape is drawn in: its bounding box plus a 10 % pad, so the stroke
  // never clips at the card's edge.
  const box = $derived(outlineViewBox(points));
  const d = $derived(box ? ringPath(points) : '');
  const tight = $derived(boxed ? outlineViewBox(points, 0) : null);
</script>

{#if box}
  <svg viewBox="{box.x} {box.y} {box.w} {box.h}" preserveAspectRatio="xMidYMid meet" role="img" aria-label="tool outline">
    <path
      {d}
      style:fill
      style:stroke
      stroke-width={strokePx ?? Math.max(box.w, box.h) * 0.018}
      stroke-linejoin="round"
      vector-effect={strokePx === undefined ? undefined : 'non-scaling-stroke'}
    />
    {#if tight}
      <rect
        x={tight.x}
        y={tight.y}
        width={tight.w}
        height={tight.h}
        fill="none"
        stroke="var(--muted)"
        stroke-dasharray="4 3"
        vector-effect="non-scaling-stroke"
      />
    {/if}
  </svg>
{:else}
  <span class="empty">{empty}</span>
{/if}

<style>
  svg {
    width: 100%;
    height: 100%;
    display: block;
  }
  .empty {
    color: var(--dim);
    font-size: 0.78rem;
  }
</style>

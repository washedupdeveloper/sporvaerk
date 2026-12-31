<script lang="ts">
  import { curve, MAX_KNOTS, type Knot } from '../lib/section';

  /** One cross section drawn to scale in mm: its points to drag, the photo of that view behind
   *  it, and zoom and pan. `off` is what the other line adds under a point and `unit` the mm one
   *  step of rise stands for. */
  let {
    name,
    title,
    knots,
    off,
    unit,
    cap,
    length,
    photo = undefined,
    fade,
    onchange,
  }: {
    name: string;
    title: string;
    knots: Knot[];
    off: (at: number) => number;
    unit: number;
    /** The most a point's rise may be. */
    cap: number;
    /** The line's length, mm. */
    length: number;
    photo?: { url: string; width: number; height: number; place: (length: number, tall: number, base: number) => string };
    fade: number;
    onchange: (knots: Knot[]) => void;
  } = $props();

  const SAMPLES = Array.from({ length: 201 }, (_, i) => i / 200);
  const level = (t: number) => off(t) + curve(knots, t) * unit;

  /** The drawing's height in mm: room for the photo's view of the tool, at least; kept still
   *  while a point is dragged. */
  let held = $state<number | null>(null);
  const tall = $derived(
    held ?? Math.ceil(Math.max(Math.max(...SAMPLES.map(level)) * 1.25, photo ? length * 0.45 : 0, length * 0.2) / 10) * 10,
  );
  const text = $derived(length / 32);
  const full = $derived({ x: -text * 3, y: -text, w: length + text * 4, h: tall + text * 3 });

  let zoom = $state(1);
  let middle = $state<{ x: number; y: number } | null>(null);
  const view = $derived.by(() => {
    const [w, h] = [full.w / zoom, full.h / zoom];
    const at = middle ?? { x: full.x + full.w / 2, y: full.y + full.h / 2 };
    return { x: at.x - w / 2, y: at.y - h / 2, w, h };
  });

  function zoomTo(next: number, about = { x: view.x + view.w / 2, y: view.y + view.h / 2 }) {
    const z = Math.min(8, Math.max(1, next));
    const keep = zoom / z;
    middle =
      z === 1
        ? null
        : { x: about.x + (view.x + view.w / 2 - about.x) * keep, y: about.y + (view.y + view.h / 2 - about.y) * keep };
    zoom = z;
  }

  let svg = $state<SVGSVGElement>();
  function at(e: { clientX: number; clientY: number }) {
    const m = svg?.getScreenCTM();
    if (!m) return { x: 0, y: 0 };
    const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(m.inverse());
    return { x: p.x, y: p.y };
  }

  // not passive, so the wheel zooms the graph without also scrolling the panel
  $effect(() => {
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      zoomTo(zoom * (e.deltaY < 0 ? 1.25 : 0.8), at(e));
    };
    const el = svg;
    el?.addEventListener('wheel', wheel, { passive: false });
    return () => el?.removeEventListener('wheel', wheel);
  });

  let picked = $state<number | null>(null);
  const sel = $derived(picked !== null && knots[picked] ? picked : null);
  let dragging = $state<number | null>(null);
  let pan: { x: number; y: number } | null = null;

  /** Put point `i` at `t` along and `mm` high, between its neighbours; the ends stay ends. */
  function move(i: number, t: number, mm: number) {
    const last = knots.length - 1;
    const x = i === 0 ? 0 : i === last ? 1 : Math.min(knots[i + 1].at, Math.max(knots[i - 1].at, t));
    const rise = Math.min(cap, Math.max(0, (mm - off(x)) / unit));
    onchange(knots.map((k, j) => (j === i ? { ...k, at: x, rise } : k)));
  }

  function insert(i: number, knot: Knot) {
    onchange([...knots.slice(0, i), knot, ...knots.slice(i)]);
    picked = i;
  }

  /** A new point at the line's end; the old end steps back to the middle of the last stretch,
   *  so the line keeps its shape until the new point is dragged. */
  function append() {
    const last = knots[knots.length - 1];
    const back = (knots[knots.length - 2].at + 1) / 2;
    onchange([...knots.slice(0, -1), { ...last, at: back, rise: curve(knots, back) }, { ...last }]);
    picked = knots.length - 1;
  }

  function addAt(t: number) {
    const i = knots.findIndex((k) => k.at > t);
    if (i > 0) insert(i, { at: t, rise: curve(knots, t), sharp: knots[i].sharp });
  }

  function down(e: PointerEvent, i: number | null) {
    e.preventDefault();
    e.stopPropagation();
    svg?.setPointerCapture?.(e.pointerId);
    if (i === null) {
      pan = { x: e.clientX, y: e.clientY };
    } else {
      picked = dragging = i;
      held = tall;
    }
  }

  function drag(e: PointerEvent) {
    if (dragging !== null) {
      const p = at(e);
      move(dragging, p.x / length, tall - p.y);
    } else if (pan && zoom > 1) {
      const px = svg?.getScreenCTM()?.a || 1;
      middle = { x: view.x + view.w / 2 - (e.clientX - pan.x) / px, y: view.y + view.h / 2 - (e.clientY - pan.y) / px };
      pan = { x: e.clientX, y: e.clientY };
    }
  }

  function up() {
    dragging = null;
    pan = null;
    held = null;
  }

  function nudge(e: KeyboardEvent, i: number) {
    const [dx, dy] = { ArrowLeft: [-0.005, 0], ArrowRight: [0.005, 0], ArrowUp: [0, 0.5], ArrowDown: [0, -0.5] }[e.key] ?? [0, 0];
    if (!dx && !dy) return;
    e.preventDefault();
    move(i, knots[i].at + dx, level(knots[i].at) + dy);
  }

  const steps = (to: number, step: number) => Array.from({ length: Math.floor(to / step) + 1 }, (_, i) => i * step);
  const across = $derived(steps(length, length > 120 ? 50 : 20));
  const heights = $derived(steps(tall, 10));
  const line = $derived(SAMPLES.map((t, i) => `${i ? 'L' : 'M'} ${t * length} ${tall - level(t)}`).join(' '));
  const size = $derived(text / Math.sqrt(zoom) / 1.6);
  const shown = (mm: number) => Math.round(mm * 10) / 10;
</script>

<div class="row">
  <h5>{title}</h5>
  <span class="zooms">
    <button type="button" class="ghost" aria-label="Zoom out" disabled={zoom <= 1} onclick={() => zoomTo(zoom / 1.5)} data-testid="section-{name}-zoom-out">−</button>
    <button type="button" class="ghost" aria-label="Zoom in" disabled={zoom >= 8} onclick={() => zoomTo(zoom * 1.5)} data-testid="section-{name}-zoom-in">+</button>
    <button type="button" class="ghost" disabled={zoom === 1} onclick={() => zoomTo(1)}>Fit</button>
  </span>
</div>
<svg
  bind:this={svg}
  class="graph"
  viewBox="{view.x} {view.y} {view.w} {view.h}"
  role="application"
  aria-label="Floor from {title}, in mm"
  data-testid="section-{name}"
  onpointerdown={(e) => down(e, null)}
  onpointermove={drag}
  onpointerup={up}
  onpointercancel={up}
  ondblclick={(e) => addAt(at(e).x / length)}
>
  {#if photo && fade > 0}
    <image
      href={photo.url}
      width={photo.width}
      height={photo.height}
      opacity={fade}
      transform={photo.place(length, tall, off(0.5))}
      preserveAspectRatio="none"
    />
  {/if}
  {#each heights as h (h)}
    <line class="rule" x1="0" x2={length} y1={tall - h} y2={tall - h} />
    <text x={-size * 0.4} y={tall - h} font-size={size} text-anchor="end" dominant-baseline="central">{h}</text>
  {/each}
  {#each across as x (x)}
    <line class="rule" x1={x} x2={x} y1="0" y2={tall} />
    <text {x} y={tall + size * 1.2} font-size={size} text-anchor="middle">{x}</text>
  {/each}
  <text x={length} y={tall + size * 2.4} font-size={size} text-anchor="end">mm</text>
  <path class="floor" d={`${line} L ${length} ${tall} L 0 ${tall} Z`} />
  <path class="line" d={line} />
  {#each knots as k, i (i)}
    <circle
      class={['grip', { picked: picked === i }]}
      cx={k.at * length}
      cy={tall - level(k.at)}
      r={size * 0.42}
      role="slider"
      tabindex="0"
      aria-label="Point {i + 1}"
      aria-valuenow={shown(level(k.at))}
      data-testid="section-{name}-{i}"
      onpointerdown={(e) => down(e, i)}
      onfocus={() => (picked = i)}
      onkeydown={(e) => nudge(e, i)}
    />
  {/each}
</svg>
<div class="row">
  <button type="button" class="ghost" disabled={knots.length >= MAX_KNOTS} onclick={append} data-testid="section-{name}-add">Add point</button>
  {#if sel !== null}
    <label>
      Rise (mm)
      <input
        type="number"
        step="0.5"
        min="0"
        value={shown(level(knots[sel].at))}
        data-testid="section-rise"
        onchange={(e) => move(sel, knots[sel].at, Number(e.currentTarget.value))}
      />
    </label>
    <span class="where">at {shown(knots[sel].at * length)} mm</span>
    <button
      type="button"
      class="ghost"
      aria-pressed={!!knots[sel].sharp}
      data-testid="section-sharp"
      onclick={() => onchange(knots.map((k, j) => (j === sel ? { ...k, sharp: !k.sharp } : k)))}
    >
      {knots[sel].sharp ? 'Sharp turn' : 'Smooth turn'}
    </button>
    <button
      type="button"
      class="ghost"
      disabled={sel === 0 || sel === knots.length - 1}
      data-testid="section-remove"
      onclick={() => (onchange(knots.filter((_, j) => j !== sel)), (picked = null))}
    >
      Remove point
    </button>
  {/if}
</div>

<style>
  h5 {
    margin: 0;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .zooms {
    display: flex;
    gap: var(--space-1, 0.25rem);
    margin-left: auto;
  }
  svg {
    width: 100%;
    max-height: 22rem;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: 8px;
    touch-action: none;
    user-select: none;
    cursor: move;
  }
  .rule,
  .floor,
  .line {
    fill: none;
    vector-effect: non-scaling-stroke;
    pointer-events: none;
  }
  .rule {
    stroke: var(--line-2);
    stroke-width: 1;
    opacity: 0.6;
  }
  .floor {
    fill: var(--accent-muted);
    fill-opacity: 0.35;
  }
  .line {
    stroke: var(--accent);
    stroke-width: 1.5;
  }
  text {
    fill: var(--muted);
    pointer-events: none;
  }
  .grip {
    /* as the paper corners' handles: see-through, so the photo shows */
    fill: rgba(122, 184, 255, 0.45);
    stroke: #fff;
    stroke-width: 1;
    vector-effect: non-scaling-stroke;
    cursor: grab;
  }
  .grip.picked {
    fill: var(--accent);
    fill-opacity: 0.6;
    stroke: var(--accent);
  }
  label {
    margin: 0;
    font-size: var(--text-xs);
  }
  input {
    display: block;
    width: 5rem;
  }
  .where {
    color: var(--muted);
  }
</style>

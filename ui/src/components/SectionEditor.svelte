<script lang="ts">
  import { correctedPreviewUrl, type Point } from '../lib/api';
  import { bounds } from '../lib/selection';
  import { curve, frame, isStraight, placeAcross, reread, type Mark, type Section } from '../lib/section';
  import type { backdrops } from '../lib/sideProfile';
  import SectionGraph from './SectionGraph.svelte';

  /** A crosshair on the tool's outline and the floor's cross section along each of its lines,
   *  as points to drag. `guess` is what shows until `value`, the user's own. `smooth` and
   *  `traced` are what the photos give, evened out or through their own points. */
  let {
    outline,
    guess,
    value,
    onchange,
    smooth,
    traced = undefined,
    photo = undefined,
    photos = undefined,
  }: {
    outline: Point[];
    guess: Section;
    value: Section | null;
    onchange: (next: Section | null) => void;
    smooth: Section;
    traced?: Section;
    /** The traced photo behind the outline, placed in the outline's frame. */
    photo?: { url: string; width: number; height: number; transform: string };
    /** The side and end photos to show behind the two graphs. */
    photos?: ReturnType<typeof backdrops>;
  } = $props();

  type Key = 'length' | 'width';

  const box = $derived(bounds(outline));
  const pad = $derived(Math.max(box.maxX - box.minX, box.maxY - box.minY) * 0.12);
  let centre = $state<Point | null>(null);
  let turned = $state<number | null>(null);
  const mark = $derived<Mark>({
    ...(centre ?? { x: (box.minX + box.maxX) / 2, y: (box.minY + box.maxY) / 2 }),
    deg: value?.deg ?? turned ?? guess.deg,
  });
  const model = $derived(value ?? (mark.deg === guess.deg ? guess : reread(outline, guess, mark)));

  const lines = $derived(frame(outline, model.deg));
  const here = $derived(lines.at(mark));
  const f = $derived(Math.min(1, Math.max(0, here.f)));
  const cross = $derived(lines.across(f));
  /** The two lines' ends: A to B along, C to D across. */
  const ends = $derived({
    A: lines.point(0, here.v),
    B: lines.point(1, here.v),
    C: lines.point(f, cross[0]),
    D: lines.point(f, cross[1]),
  });
  const knob = $derived(pad / 4);
  const handle = $derived(lines.point(-knob / (Math.hypot(ends.B.x - ends.A.x, ends.B.y - ends.A.y) || 1) / 0.5, here.v));

  /** Each graph: its points, what the other line adds under one of them, the mm one unit of rise
   *  stands for and the line's length. */
  const graphs = $derived.by(() => {
    const beside = (t: number) => {
      const at = placeAcross(lines, t, here.v);
      return curve(model.width, at.t) * at.width;
    };
    const wide = cross[1] - cross[0];
    const under = curve(model.length, f);
    const long = Math.hypot(ends.B.x - ends.A.x, ends.B.y - ends.A.y);
    return [
      { key: 'length' as Key, title: 'A to B', knots: model.length, off: beside, unit: 1, cap: 500, length: long },
      { key: 'width' as Key, title: 'C to D', knots: model.width, off: () => under, unit: wide, cap: 1, length: wide },
    ];
  });
  /** The photos show the lines as they were read; turned, they no longer line up. */
  const behind = (key: Key) => {
    const shot = photos && Math.abs((model.deg - photos.deg) % 360) < 0.5 ? photos[key] : undefined;
    return shot && { ...shot, url: correctedPreviewUrl(shot.id, 0) };
  };
  let fade = $state(35);

  const exact = $derived(isStraight(model));
  function choose(next: Section) {
    turned = null;
    onchange(next);
  }

  let dragging = $state<'centre' | 'turn' | null>(null);
  let turnFrom: Section | null = null;

  function svgPoint(e: MouseEvent): Point {
    const svg = (e.currentTarget as Element).closest('svg') ?? (e.currentTarget as SVGSVGElement);
    const m = svg.getScreenCTM();
    if (!m) return { x: 0, y: 0 };
    const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(m.inverse());
    return { x: p.x, y: p.y };
  }

  function grab(e: PointerEvent, what: 'centre' | 'turn') {
    e.preventDefault();
    (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
    dragging = what;
    turnFrom = value;
  }

  function release() {
    dragging = null;
  }

  function dragMark(e: PointerEvent) {
    const p = svgPoint(e);
    if (dragging === 'centre') {
      centre = { x: Math.min(box.maxX, Math.max(box.minX, p.x)), y: Math.min(box.maxY, Math.max(box.minY, p.y)) };
    } else if (dragging === 'turn') {
      let deg = (Math.atan2(mark.y - p.y, mark.x - p.x) * 180) / Math.PI;
      const square = Math.round(deg / 90) * 90;
      deg = Math.abs(deg - square) < 4 ? square : Math.round(deg);
      turned = deg;
      if (turnFrom) onchange(reread(outline, turnFrom, { ...mark, deg }));
    }
  }

</script>

<div class="section" data-testid="section-editor">
  <div class="row" role="group" aria-label="Floor profile">
    <span>Profile</span>
    <button
      type="button"
      class={['ghost', { on: exact }]}
      aria-pressed={exact}
      disabled={!traced}
      onclick={() => traced && choose(traced)}
      data-testid="section-exact"
    >
      As traced
    </button>
    <button type="button" class={['ghost', { on: !exact }]} aria-pressed={!exact} onclick={() => choose(smooth)} data-testid="section-smooth">
      Smoothed
    </button>
  </div>
  <p class="muted">
    {#if !traced}
      As traced needs the side or end photos, traced when the tool is saved.
    {:else if exact}
      Straight lines through the points traced on your side and end photos.
    {:else}
      A curve with the bumps of the traced edge evened out.
    {/if}
  </p>
  <p class="muted">Drag the crosshair's middle to move it, and its circle to turn it.</p>
  <svg
    class="outline"
    viewBox="{box.minX - pad} {box.minY - pad} {box.maxX - box.minX + pad * 2} {box.maxY - box.minY + pad * 2}"
    role="application"
    aria-label="Cross section crosshair"
  >
    {#if photo}
      <image href={photo.url} width={photo.width} height={photo.height} transform={photo.transform} preserveAspectRatio="none" />
    {/if}
    <path class="ring" d={`M ${outline.map((p) => `${p.x} ${p.y}`).join(' L ')} Z`} />
    <path class="cut" d={`M ${handle.x} ${handle.y} L ${ends.B.x} ${ends.B.y} M ${ends.C.x} ${ends.C.y} L ${ends.D.x} ${ends.D.y}`} />
    {#each Object.entries(ends) as [name, p] (name)}
      <text x={p.x + knob * 0.6} y={p.y - knob * 0.4} font-size={knob * 2}>{name}</text>
    {/each}
    <circle
      class="grip"
      cx={handle.x}
      cy={handle.y}
      r={knob}
      role="button"
      tabindex="-1"
      aria-label="Turn the crosshair"
      data-testid="section-turn"
      onpointerdown={(e) => grab(e, 'turn')}
      onpointermove={dragMark}
      onpointerup={release}
    />
    <circle
      class="grip"
      cx={mark.x}
      cy={mark.y}
      r={knob}
      role="button"
      tabindex="-1"
      aria-label="Move the crosshair"
      data-testid="section-move"
      onpointerdown={(e) => grab(e, 'centre')}
      onpointermove={dragMark}
      onpointerup={release}
    />
  </svg>

  <p class="muted">The pocket floor along each line, to scale in mm. A higher point is a shallower spot. Double-click adds a point, the wheel zooms and a drag on the background pans.</p>
  {#if behind('length') || behind('width')}
    <label class="fade">
      Photo behind
      <input type="range" min="0" max="100" bind:value={fade} data-testid="section-fade" />
    </label>
  {/if}
  {#each graphs as g (g.key)}
    <SectionGraph
      name={g.key}
      title={g.title}
      knots={g.knots}
      off={g.off}
      unit={g.unit}
      cap={g.cap}
      length={g.length}
      photo={behind(g.key)}
      fade={fade / 100}
      onchange={(knots) => onchange({ ...model, [g.key]: knots })}
    />
  {/each}
  {#if value}
    <button type="button" class="ghost" onclick={() => ((turned = null), onchange(null))} data-testid="section-reset">
      Back to the best guess
    </button>
  {/if}
</div>

<style>
  .section {
    display: grid;
    gap: var(--space-2);
    font-size: var(--text-xs);
  }
  p {
    margin: 0;
  }
  .outline {
    width: 100%;
    max-height: 22rem;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: 8px;
    touch-action: none;
    user-select: none;
  }
  .ring,
  .cut {
    fill: none;
    vector-effect: non-scaling-stroke;
    stroke-width: 1.5;
  }
  .ring {
    stroke: #7ab8ff;
  }
  .cut {
    stroke: var(--danger);
  }
  text {
    fill: var(--danger);
    pointer-events: none;
  }
  .grip {
    fill: rgba(122, 184, 255, 0.45);
    stroke: #fff;
    stroke-width: 1;
    vector-effect: non-scaling-stroke;
    cursor: grab;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .on {
    border-color: var(--accent);
    color: var(--accent);
  }
  .fade {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    font-size: var(--text-xs);
  }
</style>

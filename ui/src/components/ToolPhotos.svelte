<script lang="ts">
  import Icon from './Icon.svelte';
  import StatusMark from './StatusMark.svelte';
  import { setTraceReference, setTraceSheet, tracePhoto, uploadTrace, type Point } from '../lib/api';
  import { depthFrom, generatable, shotState, type Sheet, type ToolShots } from '../lib/sideProfile';
  import { cornersFromPairs, cornersToPairs, insetQuad, largestOutline, orderCorners } from '../lib/trace';

  /** The extra photos of a tool being traced. They are held until the tool is saved. Each is
   *  uploaded; once it has been looked at in the left pane, where its scale points are placed,
   *  Generate traces every one not traced yet, one at a time. Traced side and end photos shape the pocket floor; the back is only
   *  kept with the tool. */
  let {
    shots,
    outline,
    model,
    onshots,
    onshow,
  }: {
    shots: ToolShots;
    /** The traced outline, empty until there is one. */
    outline: Point[];
    model: string;
    onshots: (change: (s: ToolShots) => ToolShots) => void;
    /** Put a view's photo in the left pane. */
    onshow: (view: string) => void;
  } = $props();

  const SIDES = [
    { view: 'left', name: 'Left side', hint: 'Lying on its side. Sets the depth.' },
    { view: 'right', name: 'Right side', hint: 'Also sets the depth.' },
  ];
  const MORE = [
    { view: 'back', name: 'Back', hint: 'Kept for reference.' },
    { view: 'top', name: 'Top', hint: 'End on. Curves the floor across.' },
    { view: 'bottom', name: 'Bottom', hint: 'End on. Curves the floor across.' },
  ];


  const urls = $derived(
    Object.fromEntries(Object.entries(shots.files).map(([v, f]) => [v, URL.createObjectURL(f)])),
  );
  $effect(() => {
    const made = Object.values(urls);
    return () => made.forEach((url) => URL.revokeObjectURL(url));
  });

  const depth = $derived.by(() => {
    const p = depthFrom(shots, outline.length < 3 ? [] : outline);
    const unread = ['left', 'right'].some((v) => shots.files[v]) && !shots.reading;
    if (!p) return unread ? 'Trace a side photo to set the depth.' : '';
    if (outline.length < 3) return 'Photos read. They set the depth when the bin is made.';
    const thick = p.stations.map((s) => s.thickness_mm);
    const given = p.sides === 0 ? 'The end photo gives' : p.sides === 1 ? 'The side photo gives' : 'The side photos give';
    const curve = p.cross.some((v) => v > 0) ? ', curved across by the end view' : '';
    const text = `${given} ${Math.min(...thick)} to ${Math.max(...thick)} mm of depth${curve}.`;
    if (p.sideLength === null || Math.abs(p.sideLength - p.toolLength) <= p.toolLength * 0.1) return text;
    return `${text} It measures ${Math.round(p.sideLength)} mm long and the outline ${Math.round(p.toolLength)} mm, so check it.`;
  });

  /** A map without one view, unset once empty. */
  function omit<T>(map: Record<string, T> | undefined, view: string) {
    const rest = { ...map };
    delete rest[view];
    return Object.keys(rest).length ? rest : undefined;
  }

  /** Drop what was read from a view's photo, before it is replaced or removed. */
  const forget = (s: ToolShots, view: string): ToolShots => ({
    ...s,
    sheets: omit(s.sheets, view),
    traces: omit(s.traces, view),
    reading: omit(s.reading, view),
    errors: omit(s.errors, view),
    turns: omit(s.turns, view),
    tops: omit(s.tops, view),
    backwards: omit(s.backwards, view),
  });

  /** The photo whose trash can was pressed once: a second press within a few seconds deletes. */
  let armed = $state('');
  let disarm: ReturnType<typeof setTimeout> | undefined;
  $effect(() => () => clearTimeout(disarm));

  function bin(view: string) {
    clearTimeout(disarm);
    if (armed === view) {
      armed = '';
      remove(view);
      return;
    }
    armed = view;
    disarm = setTimeout(() => (armed = ''), 3000);
  }

  function add(view: string, input: HTMLInputElement) {
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    armed = '';
    onshots((s) => ({ ...forget(s, view), files: { ...s.files, [view]: file } }));
    void upload(view, file);
  }

  function remove(view: string) {
    onshots((s) => ({ ...forget(s, view), files: omit(s.files, view) ?? {} }));
  }

  /** Change a view's state, unless its photo was removed or replaced: then stop working on it. */
  function settle(view: string, file: File, change: (s: ToolShots) => Partial<ToolShots>) {
    if (shots.files[view] !== file) return false;
    onshots((s) => ({ ...s, ...change(s) }));
    return true;
  }

  const step = (view: string, file: File, text: string) =>
    settle(view, file, (s) => ({ reading: { ...s.reading, [view]: text }, errors: omit(s.errors, view) }));

  const fail = (view: string, file: File, e: unknown) =>
    settle(view, file, (s) => ({
      reading: omit(s.reading, view),
      errors: { ...s.errors, [view]: e instanceof Error ? e.message : String(e) },
    }));

  /** Upload a photo and seed its scale points; nothing is scaled or traced yet. */
  async function upload(view: string, file: File) {
    step(view, file, 'Uploading…');
    try {
      const up = await uploadTrace(file);
      const { id, width, height, corners } = up.trace;
      const half = Math.min(width, height) * 0.25;
      const sheet: Sheet = {
        id,
        width,
        height,
        // no paper found: start on the caliper, as the front does
        mode: up.paper ? 'sheet' : 'reference',
        paper: up.paper ?? 'a4',
        corners: corners ? cornersFromPairs(corners) : insetQuad(width, height),
        start: { x: width / 2 - half, y: height / 2 },
        end: { x: width / 2 + half, y: height / 2 },
        mm: '',
      };
      settle(view, file, (s) => ({ reading: omit(s.reading, view), sheets: { ...s.sheets, [view]: sheet } }));
    } catch (e) {
      fail(view, file, e);
    }
  }

  /** Traces run one at a time, in the order asked, while other photos are worked on. */
  let queue = Promise.resolve();
  export function trace(views: string[]) {
    for (const view of views) {
      const file = shots.files[view];
      if (step(view, file, 'Queued')) queue = queue.then(() => traceShot(view, file));
    }
  }

  /** Scale a photo by its paper or caliper points, unless its upload holds that scale already. */
  async function scaleShot(view: string, file: File) {
    if (shots.files[view] !== file) return false;
    const sheet = shots.sheets![view];
    if (sheet.scaled) return true;
    if (!step(view, file, 'Scaling…')) return false;
    try {
      const { id, start, end } = sheet;
      if (sheet.mode === 'reference') await setTraceReference(id, [start.x, start.y], [end.x, end.y], Number(sheet.mm));
      else await setTraceSheet(id, cornersToPairs(orderCorners(sheet.corners)), sheet.paper);
      // points moved while it ran are still to be sent
      return settle(view, file, (s) =>
        s.sheets![view] === sheet ? { sheets: { ...s.sheets, [view]: { ...sheet, scaled: true } } } : {},
      );
    } catch (e) {
      fail(view, file, e);
      return false;
    }
  }

  /** Scale a photo and trace it, as the front photo is. */
  async function traceShot(view: string, file: File) {
    if (!(await scaleShot(view, file))) return;
    const sheet = shots.sheets![view];
    try {
      // the model gives no percentage, so the step is all there is to show
      if (!step(view, file, 'Tracing…')) return;
      const traced = await tracePhoto(sheet.id, model);
      const i = largestOutline(traced.outlines);
      if (i === null) throw new Error(`No tool found in the ${view} photo.`);
      settle(view, file, (s) => ({
        reading: omit(s.reading, view),
        traces: { ...s.traces, [view]: { id: sheet.id, traced } },
      }));
    } catch (e) {
      fail(view, file, e);
    }
  }
</script>

{#snippet card(slot: { view: string; name: string; hint: string })}
  <figure data-testid={`photo-${slot.view}`}>
    <label class={{ frame: true, empty: !urls[slot.view] }}>
      {#if urls[slot.view]}
        <img src={urls[slot.view]} alt={`${slot.name} of the tool`} />
      {:else}
        <span class="plus" aria-hidden="true">+</span>
      {/if}
      {#if shots.reading?.[slot.view]}
        <span class="state" role="status">
          {shots.reading[slot.view]}
          <progress aria-label={`Working on the ${slot.name} photo`}></progress>
        </span>
      {/if}
      <input
        type="file"
        accept="image/*"
        aria-label={`Upload the ${slot.name} photo`}
        onchange={(e) => add(slot.view, e.currentTarget)}
      />
    </label>
    {#if urls[slot.view] && shotState(shots, slot.view)}
      <StatusMark state={shotState(shots, slot.view)} error={shots.errors?.[slot.view]} />
    {/if}
    {#if urls[slot.view]}
      <button
        type="button"
        class={['trash', armed === slot.view && 'armed']}
        aria-label={`${armed === slot.view ? 'Confirm deleting' : 'Delete'} the ${slot.name} photo`}
        title={armed === slot.view ? 'Press again to delete' : 'Delete'}
        onclick={() => bin(slot.view)}
      >
        <Icon name="trash" />
      </button>
    {/if}
    <figcaption>
      <strong>{slot.name}</strong>
      {#if shots.sheets?.[slot.view] && !shots.traces?.[slot.view] && !shots.reading?.[slot.view]}
        <button type="button" onclick={() => onshow(slot.view)}>Place points</button>
      {/if}
      {#if shots.traces?.[slot.view] && !shots.reading?.[slot.view]}
        <button type="button" onclick={() => trace([slot.view])}>Regenerate</button>
      {/if}
      {#if shots.errors?.[slot.view]}
        <span class="error" role="alert">{shots.errors[slot.view]}</span>
      {/if}
      <span>{slot.hint}</span>
    </figcaption>
  </figure>
{/snippet}

<p class="note">Front is the photo you're tracing. More photos are optional; pick one beside the photo to check its points.</p>
<div class="cards">
  {#each SIDES as slot (slot.view)}
    {@render card(slot)}
  {/each}
</div>
{#if depth}
  <p class="note" role="status" data-testid="photo-note">{depth}</p>
{/if}
<details>
  <summary class="advanced">More angles (advanced)</summary>
  <div class="cards">
    {#each MORE as slot (slot.view)}
      {@render card(slot)}
    {/each}
  </div>
</details>

<style>
  .error {
    width: 100%;
    color: var(--error, #e5534b);
  }
  .cards {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
    margin: 0.4rem 0;
  }
  figure {
    position: relative;
    margin: 0;
  }
  .trash {
    position: absolute;
    top: 0.3rem;
    right: 0.3rem;
    display: grid;
    place-items: center;
    padding: 0.25rem;
    color: var(--danger);
    border-color: var(--danger);
    background: var(--elevated);
  }
  .trash.armed :global(svg) {
    fill: currentColor;
  }
  .frame {
    position: relative;
    display: grid;
    place-items: center;
    height: 9rem;
    overflow: hidden;
    border: 1px solid var(--line-2);
    border-radius: var(--radius);
    background: var(--elevated);
    cursor: pointer;
  }
  .frame.empty {
    border-style: dashed;
  }
  .frame:focus-within,
  .frame:hover {
    border-color: var(--accent);
  }
  /* Taken out of the grid, so a tall photo cannot grow its row and be cut off. */
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .state {
    position: absolute;
    inset: auto 0 0;
    display: grid;
    gap: 0.2rem;
    padding: 0.3rem 0.5rem;
    background: var(--elevated);
    font-size: var(--text-xs);
  }
  .plus {
    color: var(--muted);
    font-size: 1.5rem;
  }
  /* The frame is the button: the input stays focusable but unseen. */
  .frame input {
    position: absolute;
    opacity: 0;
    width: 1px;
    height: 1px;
  }
  figcaption {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0.2rem;
    margin-top: 0.25rem;
    font-size: var(--text-xs);
  }
  figcaption span {
    width: 100%;
    color: var(--muted);
  }
  summary {
    font-size: var(--text-xs);
  }
  .note {
    color: var(--muted);
    font-size: var(--text-xs);
  }
</style>

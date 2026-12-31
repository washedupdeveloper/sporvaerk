<script lang="ts">
  import {
    correctedPreviewUrl,
    maskPreviewUrl,
    type Point,
    type TraceSession,
    type Traced,
    type TracedOutline,
    type Uploaded,
  } from '../lib/api';
  import {
    clampPoint,
    cornersFromPairs,
    cornersToPairs,
    insetQuad,
    orderCorners,
    formatSeconds,
    largestOutline,
    outlinePaths,
    polygonPoints,
    ringPath,
    smoothLevelLabel,
    symmetryPercent,
  } from '../lib/trace';
  import {
    MIN_OUTLINE_POINTS,
    pickedBox,
    transformPicked,
    deletePoint,
    editCursor,
    insertPointOnEdge,
    midpoints,
    movePoint,
    pressTarget,
    type PressTarget,
  } from '../lib/edit';
  import {
    POINT_SHORTCUTS,
    isTypingTarget,
    matchPointShortcut,
    type PointShortcutId,
  } from '../lib/shortcuts';
  import {
    canRedo,
    canUndo,
    current,
    record,
    redo,
    startHistory,
    undo,
    type History,
  } from '../lib/history';
  import { bounds, transformPoint, type Transform } from '../lib/selection';
  import { alignedNote, outlineSummary, scaleSummary, traceSummaryLine } from '../lib/summary';
  import {
    IDENTITY,
    ZOOM_STEP,
    contentBoxOf,
    handleRadius,
    imageLength,
    NUDGE_MM,
    NUDGE_MM_SHIFT,
    nudgeDelta,
    panBy,
    stageTransform,
    toImagePoint,
    zoomAbout,
    zoomTo,
    type Box,
    type ZoomState,
  } from '../lib/zoom';
  import { outlineActionRow, scaleViewLabel, showCandidatePicker } from '../lib/outlineActions';
  import { EDITOR_TOOL_GROUPS, ariaShortcut, chordLabel, type EditorToolId } from '../lib/editorTools';
  import { onDestroy, untrack } from 'svelte';
  import Icon from './Icon.svelte';
  import ToolPhotos from './ToolPhotos.svelte';
  import SectionEditor from './SectionEditor.svelte';
  import { fromPhotos } from '../lib/section';
  import StatusMark from './StatusMark.svelte';
  import {
    backdrops,
    defaultTop,
    flippedAcross,
    flippedDown,
    frontOffset,
    generatable,
    NO_TURN,
    rotated,
    hasScale,
    shotState,
    shownEdge,
    turnVector,
    unturnVector,
    type ToolShots,
    type Turn,
  } from '../lib/sideProfile';

  let {
    uploaded,
    session,
    photoUrl,
    correctedUrl,
    maskUrl,
    traced,
    picked,
    busy,
    error,
    tracing,
    traceMs,
    model,
    level,
    symmetrize,
    smoothing,
    onsheet,
    onreference,
    ontrace,
    onpick,
    onmodel,
    onsmooth,
    onsymmetry,
    onoutline,
    shots,
    onshots,
    suggestedName = null,
    oncontinue,
  }: {
    uploaded: Uploaded | null;
    session: TraceSession | null;
    photoUrl: string | null;
    correctedUrl: string | null;
    maskUrl: string | null;
    traced: Traced | null;
    picked: number | null;
    busy: boolean;
    tracing: boolean;
    traceMs: number | null;
    model: string;
    /** The outline smoothing level the trace result was derived at. */
    level: number;
    /** Whether the outline is enforced mirror-symmetric. */
    symmetrize: boolean;
    smoothing: boolean;
    error: string | null;
    onsheet: (corners: [number, number][], paper: string) => void | Promise<void>;
    onreference: (start: [number, number], end: [number, number], lengthMm: number) => void | Promise<void>;
    ontrace: (model: string) => void | Promise<void>;
    onpick: (index: number) => void;
    onmodel: (model: string) => void;
    onsmooth: (level: number, symmetrize?: boolean) => void;
    onsymmetry: (on: boolean) => void;
    /** Save a hand-edited ring (the frame TracedOutline.points uses); true on success. */
    onoutline: (points: Point[]) => Promise<boolean>;
    shots: ToolShots;
    /** The name the tool gets when none is typed. */
    suggestedName?: string | null;
    onshots: (change: (s: ToolShots) => ToolShots) => void;
    /** Hand the picked outline on to the bin view, with the name and thickness typed. */
    oncontinue: (name: string, thicknessMm: number | null) => void | Promise<void>;
  } = $props();

  type Mode = 'sheet' | 'reference';

  const PAPERS = [
    { id: 'a4', label: 'A4 — 210 × 297 mm' },
    { id: 'a3', label: 'A3 — 297 × 420 mm' },
    { id: 'letter', label: 'Letter — 216 × 279 mm' },
    { id: 'tabloid', label: 'Tabloid — 279 × 432 mm' },
  ];

  const MODELS = [
    { id: 'birefnet-v2', label: 'BiRefNet V2 — most accurate' },
    { id: 'birefnet-v2-lite', label: 'BiRefNet V2 lite — fastest' },
  ];

  // Local handle state: the user drags these before applying the scale.
  let mode = $state<Mode>('sheet');
  let paper = $state('a4');
  let corners = $state<Point[]>([]);
  let refStart = $state<Point | null>(null);
  let refEnd = $state<Point | null>(null);
  let refLength = $state('');
  /** What the saved tool is called and how thick it is; both may be left empty. */
  let toolName = $state('');
  let thickness = $state<number | null>(null);

  // One editor, two views: the uploaded photo with its scale handles, or the rectified result
  // with the mask overlaid. Each keeps its own zoom and pan so switching back loses nothing.
  let view = $state<'photo' | 'result'>('photo');
  let zoomPhoto = $state<ZoomState>({ ...IDENTITY });
  let zoomResult = $state<ZoomState>({ ...IDENTITY });
  /** The photo in the left pane: the front, or another side to check and edit. */
  let viewing = $state('front');
  const other = $derived(viewing === 'front' ? undefined : shots.traces?.[viewing]);
  /** What the result view draws: the front trace, or the viewed side's own. */
  const canvas = $derived(
    viewing === 'front'
      ? { traced, picked, url: correctedUrl, mask: maskUrl }
      : {
          traced: other?.traced ?? null,
          picked: other ? largestOutline(other.traced.outlines) : null,
          url: other ? correctedPreviewUrl(other.id, 0) : null,
          mask: other?.traced.mask_url ? maskPreviewUrl(other.id, 0) : null,
        },
  );
  const sideUrls = $derived(
    Object.entries(shots.files).map(([view, file]) => ({ view, url: URL.createObjectURL(file) })),
  );
  $effect(() => {
    const made = sideUrls;
    return () => made.forEach(({ url }) => URL.revokeObjectURL(url));
  });
  // a removed photo leaves the pane
  $effect(() => {
    if (viewing !== 'front' && !shots.files[viewing]) show('front');
  });
  const showResult = $derived(
    viewing !== 'front' ? !!other : traced !== null && correctedUrl !== null && view === 'result',
  );
  /** The photo pane's picture and sheet points: the front's, or an untraced side's. */
  const sheet = $derived(viewing === 'front' ? undefined : shots.sheets?.[viewing]);
  const pane = $derived.by(() => {
    if (sheet)
      return { ...sheet, url: sideUrls.find((s) => s.view === viewing)?.url };
    if (viewing !== 'front' || !uploaded) return null;
    const { width, height } = uploaded.trace;
    return { url: photoUrl, width, height, corners, mode, start: refStart, end: refEnd };
  });

  let photos = $state<ReturnType<typeof ToolPhotos>>();
  const sideRun = $derived(generatable(shots));

  /** How the viewed photo is shown: turned a quarter or three, its sides trade places. */
  const turn = $derived(shots.turns?.[viewing] ?? NO_TURN);
  const odd = $derived(turn.quarter % 2 === 1);
  const ratio = (w: number, h: number) => (odd ? `${h} / ${w}` : `${w} / ${h}`);
  /** The picture layer in the stage, sized so that once turned it fills the pane. */
  const orient = (w: number, h: number) =>
    `width: ${odd ? (w / h) * 100 : 100}%; height: ${odd ? (h / w) * 100 : 100}%; ` +
    `transform: translate(-50%, -50%) rotate(${turn.quarter * 90}deg) scaleX(${turn.mirror ? -1 : 1})`;

  function setTurn(next: Turn) {
    const side = viewing;
    onshots((s) => ({ ...s, turns: { ...s.turns, [side]: next } }));
  }

  /** Drop the viewed side's trace to scale it again. */
  function redoScale() {
    const side = viewing;
    onshots((s) => {
      const traces = { ...s.traces };
      delete traces[side];
      return { ...s, traces };
    });
  }

  // a side on screen no longer needs its "!"
  $effect(() => {
    if (sheet && !sheet.seen) onsheetedit({ seen: true });
  });

  /** Paper corners or a caliper length, for the photo on screen. */
  function pickMode(next: Mode) {
    if (sheet) onsheetedit({ mode: next });
    else mode = next;
  }

  /** Change the viewed side's sheet. */
  function onsheetedit(change: Partial<NonNullable<typeof sheet>>) {
    const side = viewing;
    // anything but looking at it means the scale has to be sent again
    const stale = 'seen' in change ? {} : { scaled: false };
    onshots((s) => (s.sheets?.[side] ? { ...s, sheets: { ...s.sheets, [side]: { ...s.sheets[side], ...change, ...stale } } } : s));
  }
  const zoom = $derived(showResult ? zoomResult : zoomPhoto);

  function setZoom(v: ZoomState) {
    if (showResult) zoomResult = v;
    else zoomPhoto = v;
  }

  let wrapEl = $state<HTMLElement | undefined>();
  let panning = $state(false);
  let wrapWidth = $state(0);
  let listEl = $state<HTMLElement | undefined>();
  let showMask = $state(true);
  // The slider's local value while the pointer is down; `level` is what the trace used.
  let sliderLevel = $state(0.5);
  let sliderBusy = $state(false);

  // Manual outline point editing on the picked candidate: the ring a trace answered, moved,
  // added to and cut back by hand. There is no Edit toggle: the editor is on the moment the
  // traced result exists (the Python editor's behaviour), and `editedPoints` is null until
  // the first edit. `editing` stays a name because the dock, keys and handles read it.
  const editing = $derived(canvas.traced !== null && canvas.url !== null);
  let editMode = $state<'edit' | 'remove'>('edit');
  let sectionOpen = $state(false);
  // Undo/redo over the ring: null until the first edit, then a history whose entries are
  // rings (one entry per finished drag, add, removal or nudge).
  let editHistory = $state<History<Point[]> | null>(null);
  // The ring being dragged, shown while the drag runs before it lands in the history.
  let dragPoints = $state<Point[] | null>(null);
  // What the pointer is over right now, so the cursor can say what a press would do.
  let hoverTarget = $state<PressTarget | null>(null);
  // The point the keyboard acts on: the one pressed, or tabbed to.
  /** The picked vertices; two or more move and turn as one, in a box turned by `pickTurn`. */
  let selected = $state.raw(new Set<number>());
  let pickTurn = $state(0);
  /** A Ctrl or Shift drag boxing more points. */
  let marquee = $state<{ from: Point; to: Point } | null>(null);
  // The ? shortcut list, shown under the toolbar.
  let helpOpen = $state(false);
  let editError = $state<string | null>(null);
  let editBusy = $state(false);
  let handoffBusy = $state(false);
  // Autosave: every committed edit (drag end, add, remove, undo, redo, a nudge burst) is
  // posted to the session a moment later. There is no Save control. `saveState` is reported
  // in the hint line; `lastPosted` lets the traced effect tell a save round-trip (the ring it
  // just stored coming back) from new geometry (a trace, a re-smooth), so the undo history is
  // not wiped by the answer to its own save.
  let saveState = $state<'idle' | 'saving' | 'saved' | 'failed'>('idle');
  let saveTimer: ReturnType<typeof setTimeout> | null = null;
  let pendingSave: Point[] | null = null;
  let lastPosted: Point[] | null = null;
  const SAVE_DELAY_MS = 400;
  onDestroy(() => cancelSave());

  // A trace landing shows the result and resets its zoom (the geometry is new).
  let seenTraced: Traced | null = null;
  let lastTraced: Traced | null = null;
  $effect(() => {
    const t = traced;
    if (!t) {
      seenTraced = null;
      return;
    }
    if (t === seenTraced) return;
    seenTraced = t;
    // A re-smooth answers the same photo (same model and photo_mm): only a fresh trace
    // resets the view, so dragging the slider never bumps the zoom.
    const samePhoto =
      lastTraced !== null &&
      lastTraced.model === t.model &&
      lastTraced.photo_mm[0] === t.photo_mm[0] &&
      lastTraced.photo_mm[1] === t.photo_mm[1];
    // An autosave round-trip answers the ring we just posted: not new geometry — keep the
    // view, the zoom and the undo history, and report the save.
    const saved = picked !== null ? (t.outlines[picked] ?? null) : null;
    if (lastPosted !== null && saved !== null && samePoints(saved.points, lastPosted)) {
      lastPosted = null;
      lastTraced = t;
      saveState = 'saved';
      return;
    }
    lastTraced = t;
    // a new front trace is what to look at, whichever side was up
    untrack(() => show('front'));
    view = 'result';
    if (!samePhoto) zoomResult = { ...IDENTITY };
    if (!sliderBusy && typeof t.level === 'number') sliderLevel = t.level;
    if (!samePhoto && listEl) listEl.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
    lastPosted = null;
    // A new answer (trace, re-smooth, symmetry flip) is derived geometry: the hand edits
    // belonged to the ring it replaces.
    clearEdit();
  });

  // Picking another candidate starts its ring clean.
  let lastPicked: number | null = null;
  $effect(() => {
    const p = picked;
    if (p === lastPicked) return;
    lastPicked = p;
    clearEdit();
  });

  /** A new scale, trace or smoothing redraws the ring: ask before that drops hand edits. */
  function mayRedraw(): boolean {
    const front = viewing === 'front' ? editHistory : stash.front;
    return !front || !canUndo(front) || confirm('Redraw the outline? Your point edits will be lost.');
  }

  async function commitSmooth(value: number) {
    if (!traced || sliderBusy) return;
    sliderBusy = true;
    try {
      await onsmooth(value);
    } finally {
      sliderBusy = false;
    }
  }

  function onSliderInput(event: Event) {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    sliderLevel = value;
  }

  function onSliderChange(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    if (!mayRedraw()) {
      sliderLevel = traced?.level ?? 0.5;
      input.value = String(sliderLevel);
      return;
    }
    void commitSmooth(Number(input.value));
  }

  // No paper found and nothing scaled yet: the step starts on the caliper.
  const noPaper = $derived(
    !!uploaded && !uploaded.paper && (session?.mode ?? 'none') === 'none' && (session?.corners ?? null) === null,
  );

  // A new upload seeds the handles from what the backend detected and resets the view.
  $effect(() => {
    const up = uploaded;
    if (!up) {
      corners = [];
      refStart = null;
      refEnd = null;
      return;
    }
    const w = up.trace.width;
    const h = up.trace.height;
    const detected = up.trace.corners;
    corners = detected ? cornersFromPairs(detected) : insetQuad(w, h);
    const cx = w / 2;
    const cy = h / 2;
    const half = Math.min(w, h) * 0.25;
    refStart = { x: cx - half, y: cy };
    refEnd = { x: cx + half, y: cy };
    paper = up.paper ?? 'a4';
    // back on this step, the points the front was scaled by, so it does not read as moved
    const sent = untrack(() => shots.front);
    const last = sent ? JSON.parse(sent) : [];
    if (last.length === 2) [paper, corners] = last;
    else if (last.length === 3) [refStart, refEnd, refLength] = [last[0], last[1], String(last[2])];
    // untracked, so applying a scale does not re-run this effect and re-seed the handles
    mode = up.trace.mode === 'reference' || untrack(() => noPaper) ? 'reference' : 'sheet';
    zoomPhoto = { ...IDENTITY };
    zoomResult = { ...IDENTITY };
    // The auto path traces before this step mounts: keep the result view it arrived in.
    // `seenTraced` is a plain variable, so reading it does not re-run this effect.
    view = seenTraced !== null ? 'result' : 'photo';
  });

  // What the backend said the scale is: shown, never recomputed locally.
  const mmPerPx = $derived(session?.mm_per_px ?? null);
  const scaled = $derived(mmPerPx !== null);
  const outlineCount = $derived(traced?.outlines.length ?? 0);
  const photoMmW = $derived(canvas.traced?.photo_mm[0] ?? 0);
  const photoMmH = $derived(canvas.traced?.photo_mm[1] ?? 0);
  const shownMmW = $derived(odd ? photoMmH : photoMmW);

  // The wrap's CSS width: the scale from image units to CSS pixels for handle and stroke sizes.
  $effect(() => {
    const el = wrapEl;
    if (!el) return;
    const measure = () => {
      wrapWidth = el.clientWidth;
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  });

  /** The box the stage covers: the wrap's padding box, its 1 px border excluded. */
  function contentBox(el: HTMLElement): Box {
    const r = el.getBoundingClientRect();
    return contentBoxOf(
      { left: r.left, top: r.top, width: r.width, height: r.height },
      el.clientLeft,
      el.clientTop,
      el.clientWidth,
      el.clientHeight,
    );
  }

  function wrapRect(): { width: number; height: number } {
    const b = wrapEl ? contentBox(wrapEl) : null;
    return { width: b?.width ?? 0, height: b?.height ?? 0 };
  }

  /** Map a pointer to a picture's own units (w × h) through the wrap, undoing zoom and turn. */
  function toPicture(event: { clientX: number; clientY: number }, w: number, h: number): Point | null {
    const el = wrapEl;
    if (!el) return null;
    const b = contentBox(el);
    if (b.width === 0 || b.height === 0) return null;
    const [sw, sh] = odd ? [h, w] : [w, h];
    const p = toImagePoint(zoom, event.clientX - b.left, event.clientY - b.top, b.width, b.height, sw, sh);
    const v = unturnVector({ x: p.x - sw / 2, y: p.y - sh / 2 }, turn);
    return { x: v.x + w / 2, y: v.y + h / 2 };
  }

  /** Map a pointer event to the photo pane's image pixels. */
  function toImage(event: { clientX: number; clientY: number }): Point | null {
    const p = pane && toPicture(event, pane.width, pane.height);
    return p && pane ? clampPoint(p, pane.width, pane.height) : null;
  }

  /** Wheel zoom, added non-passively so the page does not scroll under the cursor. */
  $effect(() => {
    const el = wrapEl;
    if (!el) return;
    const onwheel = (event: WheelEvent) => {
      event.preventDefault();
      const b = contentBox(el);
      // 1.15 per notch, the legacy editor's factor; exponential so out undoes in.
      const factor = Math.exp(-event.deltaY * 0.0016);
      setZoom(
        zoomAbout(zoom, factor, event.clientX - b.left, event.clientY - b.top, b.width, b.height),
      );
    };
    el.addEventListener('wheel', onwheel, { passive: false });
    return () => el.removeEventListener('wheel', onwheel);
  });

  // The cursor announces the press: a vertex is the grabbing hand, a midpoint dot or the ring
  // is the add cursor, and away from the ring the view still pans (the same hand). One hit
  // test per pointer move — the one a press runs.
  $effect(() => {
    const el = wrapEl;
    if (!el || !editing || !showResult || pickedOutline === null) {
      hoverTarget = null;
      return;
    }
    const onmove = (event: PointerEvent) => {
      hoverTarget = pressTargetAt(event);
    };
    const onleave = () => {
      hoverTarget = null;
    };
    el.addEventListener('pointermove', onmove);
    el.addEventListener('pointerleave', onleave);
    return () => {
      el.removeEventListener('pointermove', onmove);
      el.removeEventListener('pointerleave', onleave);
      hoverTarget = null;
    };
  });
  // Dragging a point or panning the view closes the hand; the rest comes from the target.
  const cursor = $derived(editCursor(hoverTarget, editMode, dragPoints !== null || panning));

  /** Drag the image to pan, but only when the pointer did not land on a handle. */
  $effect(() => {
    const el = wrapEl;
    if (!el) return;
    const ondown = (event: PointerEvent) => {
      if (event.button !== 0 || (event.target as Element | null)?.closest('.top-mark')) return;
      // Editing the ring: a press on a point grabbes it (Edit: move, Remove: cut); in Edit
      // mode a press on the ring itself inserts a point there and drags it in the same
      // gesture. Away from the ring the press pans the view.
      if (editing && showResult && pickedOutline) {
        const target = pressTargetAt(event);
        if (pressGroup(event, target)) return;
        if (target && (editMode === 'edit' || target.kind === 'vertex')) {
          beginPointEdit(event, target);
          return;
        }
      }
      // Svelte 5 delegates events to the root, so a handle's stopPropagation() arrives too
      // late to hold this listener back: skip the pan when the press landed on a handle.
      const target = event.target as Element | null;
      if (target && target.closest('.handle')) return;
      const b = contentBox(el);
      let lx = event.clientX;
      let ly = event.clientY;
      let travelled = 0;
      panning = true;
      const move = (e: PointerEvent) => {
        const dx = e.clientX - lx;
        const dy = e.clientY - ly;
        lx = e.clientX;
        ly = e.clientY;
        travelled += Math.hypot(dx, dy);
        setZoom(panBy(zoom, dx, dy, b.width, b.height));
      };
      const up = () => {
        // a click on bare photo drops the pick; a pan keeps it
        if (travelled <= 3) pick([]);
        panning = false;
        window.removeEventListener('pointermove', move);
        window.removeEventListener('pointerup', up);
      };
      window.addEventListener('pointermove', move);
      window.addEventListener('pointerup', up);
    };
    el.addEventListener('pointerdown', ondown);
    return () => el.removeEventListener('pointerdown', ondown);
  });

  function zoomIn() {
    const r = wrapRect();
    setZoom(zoomTo(zoom, zoom.scale * ZOOM_STEP, r.width, r.height));
  }

  function zoomOut() {
    const r = wrapRect();
    setZoom(zoomTo(zoom, zoom.scale / ZOOM_STEP, r.width, r.height));
  }

  function resetZoom() {
    setZoom({ ...IDENTITY });
  }

  /** Move one handle by a pointer position (drag) or by an image-pixel delta (arrow key). */
  function moveHandle(
    target: { kind: 'corner'; index: number } | { kind: 'ref'; which: 'start' | 'end' },
    p: Point,
  ) {
    const up = pane;
    if (!up) return;
    const clamped = clampPoint(p, up.width, up.height);
    if (target.kind === 'corner') {
      const next = up.corners.slice();
      next[target.index] = clamped;
      if (sheet) onsheetedit({ corners: next });
      else corners = next;
    } else if (sheet) {
      onsheetedit({ [target.which]: clamped });
    } else if (target.which === 'start') {
      refStart = clamped;
    } else {
      refEnd = clamped;
    }
  }

  // One pointer drag handler shared by corners and caliper handles.
  let drag: { kind: 'corner'; index: number } | { kind: 'ref'; which: 'start' | 'end' } | null =
    null;

  function startDrag(
    event: PointerEvent,
    target: { kind: 'corner'; index: number } | { kind: 'ref'; which: 'start' | 'end' },
  ) {
    event.preventDefault();
    drag = target;
    const move = (e: PointerEvent) => {
      if (!drag) return;
      const p = toImage(e);
      if (!p) return;
      moveHandle(drag, p);
    };
    const up = () => {
      drag = null;
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }

  /** Arrow keys nudge a focused handle by one image pixel (ten with Shift). */
  function nudge(
    event: KeyboardEvent,
    target: { kind: 'corner'; index: number } | { kind: 'ref'; which: 'start' | 'end' },
  ) {
    const d = nudgeDelta(event.key, event.shiftKey ? 10 : 1);
    if (!d) return;
    event.preventDefault();
    const current =
      target.kind === 'corner'
        ? pane?.corners[target.index]
        : pane?.[target.which];
    if (!current) return;
    const by = unturnVector({ x: d.dx, y: d.dy }, turn);
    moveHandle(target, { x: current.x + by.x, y: current.y + by.y });
  }

  /** The front's scale as it stands on screen; null when it cannot be applied. */
  const frontSig = $derived(
    mode === 'sheet'
      ? corners.length === 4
        ? JSON.stringify([paper, orderCorners(corners)])
        : null
      : refStart && refEnd && Number(refLength) > 0
        ? JSON.stringify([refStart, refEnd, Number(refLength)])
        : null,
  );

  /** Scale the front by what is on screen. */
  async function sendFront() {
    const sig = frontSig!;
    view = 'photo';
    onshots((s) => ({ ...s, front: sig }));
    if (mode === 'sheet') {
      corners = orderCorners(corners);
      await onsheet(cornersToPairs(corners), paper);
    } else {
      await onreference([refStart!.x, refStart!.y], [refEnd!.x, refEnd!.y], Number(refLength));
    }
  }

  /** Where the front stands, in the words the side photos' marks use. */
  const frontState = $derived(
    tracing
      ? 'Tracing…'
      : busy
        ? 'Scaling…'
        : traced
          ? 'Done'
          : error
            ? 'Failed'
            : scaled
              ? 'Scaled'
              : frontSig
                ? 'Ready'
                : 'Needs length',
  );
  /** The front's points have moved since they last scaled it. */
  const frontMoved = $derived(scaled && frontSig !== null && shots.front !== undefined && shots.front !== frontSig);
  const frontReady = $derived(!tracing && !busy && (traced ? frontMoved : scaled || frontSig !== null));

  /** One button: scales and traces every photo without an outline, and the front again when its
   *  points have moved. A redone side is asked for by itself. */
  async function generateOutlines() {
    photos?.trace(sideRun.ready);
    if (!frontReady) return;
    const rescale = frontSig !== null && (!scaled || frontMoved);
    // a new trace drops the edits to the outline it replaces
    if (traced && !mayRedraw()) return;
    if (rescale) await sendFront();
    if (scaled && !(rescale && error)) await ontrace(model);
  }
  const generateCount = $derived(sideRun.ready.length + (frontReady ? 1 : 0));
  const generateWhy = $derived.by(() => {
    const left = [!traced && !scaled && !frontSig && 'the front with no caliper length', ...sideRun.left].filter(Boolean).join(', ');
    if (left) return `${generateCount ? 'Skipping' : 'Nothing to generate yet:'} ${left}.`;
    return generateCount || tracing || shots.reading ? '' : 'Every photo has its outline. Regenerate redoes one.';
  });

  /** The caliper handles' distance in image pixels: the denominator the backend divides by. */
  const refSpan = $derived(
    refStart && refEnd ? Math.hypot(refEnd.x - refStart.x, refEnd.y - refStart.y) : null,
  );

  const sheetPolygon = $derived(pane?.corners.length === 4 ? polygonPoints(pane.corners) : '');
  const caliperPath = $derived(
    pane?.start && pane.end
      ? `M ${pane.start.x.toFixed(1)} ${pane.start.y.toFixed(1)} L ${pane.end.x.toFixed(1)} ${pane.end.y.toFixed(1)}`
      : '',
  );

  // Handles and strokes live inside a scaled stage, so their sizes are given in CSS pixels and
  // converted: they stay grabbable whatever the photo's resolution or the zoom.
  const imgW = $derived((odd ? pane?.height : pane?.width) ?? 0);
  const hr = $derived(handleRadius(imgW, wrapWidth, zoom.scale));
  const stroke = $derived(imageLength(3, imgW, wrapWidth, zoom.scale));
  const handleStroke = $derived(imageLength(2, imgW, wrapWidth, zoom.scale));
  const ringStroke = $derived(imageLength(1.6, shownMmW, wrapWidth, zoom.scale));
  const zoomPercent = $derived(Math.round(zoom.scale * 100));
  // The symmetry axis of the picked outline, when the trace enforced it.
  const chosenSymmetry = $derived(picked !== null ? (traced?.outlines[picked]?.symmetry ?? null) : null);

  function ringOf(o: TracedOutline): string[] {
    return outlinePaths(o);
  }

  // ---- outline point editor ---------------------------------------------------------------
  const frontOutline = $derived(traced && picked !== null ? (traced.outlines[picked] ?? null) : null);
  const pickedOutline = $derived(
    canvas.traced && canvas.picked !== null ? (canvas.traced.outlines[canvas.picked] ?? null) : null,
  );
  const editOrigin = $derived(
    pickedOutline ? { x: pickedOutline.origin_mm[0], y: pickedOutline.origin_mm[1] } : { x: 0, y: 0 },
  );
  // The traced ring the edit started from; the ring on screen (the drag preview while one
  // runs, else the history's current ring, else the traced ring); whether it differs.
  const ringBase = $derived(pickedOutline?.points ?? []);
  const editedPoints = $derived(dragPoints ?? (editHistory ? current(editHistory) : null));
  const shownPoints = $derived(editedPoints ?? ringBase);
  const shownPath = $derived(ringPath(shownPoints, editOrigin));
  /** The front ring as it stands, whichever side is on screen. */
  const frontPoints = $derived(viewing === 'front' ? shownPoints : (frontOutline?.points ?? []));
  const sectionSmooth = $derived(sectionOpen ? fromPhotos(shots, frontPoints) : { deg: 90, length: [], width: [] });
  const sectionTraced = $derived(sectionOpen && Object.keys(shots.traces ?? {}).length ? fromPhotos(shots, frontPoints, true) : undefined);
  /** As traced until the user picks otherwise. */
  const sectionGuess = $derived(sectionTraced ?? sectionSmooth);
  /** The names on the viewed photo's edges: the tool's Top on a face; on an end photo, the four
   *  faces as they lie around it. Each sits `0..3` edges clockwise of the first. */
  const endOn = $derived(viewing === 'top' || viewing === 'bottom');
  const sideOn = $derived(viewing === 'left' || viewing === 'right');
  const names = $derived<[string, number][]>(
    endOn
      ? [['Front', 0], ['Back', 2], ['Left', viewing === 'top' ? 1 : 3], ['Right', viewing === 'top' ? 3 : 1]]
      : sideOn
        ? [['Top', 0], ['Front', frontOffset(shots, viewing)]]
        : [['Top', 0]],
  );

  /** A side's Front swaps sides; any other edge takes the first name. */
  function putMark(edge: number, name: string | undefined) {
    const view = viewing;
    if (sideOn && name === 'Front') onshots((s) => ({ ...s, backwards: { ...s.backwards, [view]: !s.backwards?.[view] } }));
    else onshots((s) => ({ ...s, tops: { ...s.tops, [view]: edge } }));
  }
  /** The photo edge of the first name: as said, else by how the photo or its outline lies. */
  const mark = $derived(
    shots.tops?.[viewing] ??
      (viewing === 'top'
        ? 2
        : viewing === 'bottom'
          ? 0
          : shownPoints.length > 2
            ? defaultTop(shownPoints)
            : pane && pane.width > pane.height
              ? 3
              : 0),
  );
  /** All four edges, named or free, so a name can be put on any of them. */
  const marks = $derived(
    [0, 1, 2, 3].map((edge) => ({ edge, name: names.find(([, off]) => (mark + off) % 4 === edge)?.[0] })),
  );
  const editDirty = $derived(editedPoints !== null && !samePoints(editedPoints, ringBase));
  // The inspector's one action row: the single primary Generate Bin.
  const row = $derived(outlineActionRow({ traced: traced !== null, picked: frontOutline !== null }));
  const canUndoEdit = $derived(editHistory !== null && canUndo(editHistory));
  const canRedoEdit = $derived(editHistory !== null && canRedo(editHistory));
  // Handle sizes in the result view's units (photo millimetres), constant on screen. The
  // visible dot is small (a 166-point ring would otherwise be a wall of discs) and the stroke
  // is in the same units as the circle it outlines.
  const editHr = $derived(imageLength(4.5, shownMmW, wrapWidth, zoom.scale));
  const editStroke = $derived(imageLength(1.2, shownMmW, wrapWidth, zoom.scale));
  // One green suggestion dot per edge midpoint while Edit mode is armed (the Python editor's
  // cue). The dots are cues only: a press falls through to the ring beneath them.
  const editMidpoints = $derived(editMode === 'edit' ? midpoints(shownPoints) : []);
  // A press within this many CSS px of a vertex grabs it: the same reach at any zoom, the
  // legacy point editor's 16 px vertex hit target. Within the edge reach of the ring a press
  // inserts there; farther in it pans the view.
  const EDIT_HIT_PX = 16;
  const EDIT_EDGE_PX = 10;
  // A press within this many CSS px of a midpoint dot inserts at that dot's midpoint.
  const EDIT_DOT_PX = 8;
  const editHint = $derived(
    editMode === 'remove'
      ? 'click a point to remove it (an outline keeps at least three)'
      : selected.size > 1
        ? `${selected.size} selected: drag them to move · drag the round handle to turn (Shift 15° steps) · arrows nudge · Esc clears`
        : 'drag a point to move it · press the outline to add one · Ctrl+A or Ctrl+drag picks several · arrows nudge 0.5 mm (Shift 2 mm)',
  );
  const pick = (indices: Iterable<number>) => {
    selected = new Set(indices);
    pickTurn = 0;
  };
  /** The dashed box round a picked group, in the outline's frame; null for a lone point. */
  const groupBox = $derived(
    editMode === 'edit' && selected.size > 1
      ? pickedBox(shownPoints, selected, pickTurn, imageLength(22, shownMmW, wrapWidth, zoom.scale))
      : null,
  );
  /** Screen pixels in the result view's units, for the turn handle's drawing. */
  const handleScale = $derived(imageLength(1, shownMmW, wrapWidth, zoom.scale));

  /** The dock's one click handler: modes switch, the rest act. */
  function runTool(id: EditorToolId) {
    switch (id) {
      case 'edit':
        editMode = 'edit';
        break;
      case 'remove':
        editMode = 'remove';
        break;
      case 'undo':
        undoEdit();
        break;
      case 'redo':
        redoEdit();
        break;
      case 'reset':
        resetEdit();
        break;
      case 'keys':
        helpOpen = !helpOpen;
        break;
    }
  }

  /** A dock button is disabled when its action has nothing to do. */
  function toolDisabled(id: EditorToolId): boolean {
    if (id === 'undo') return !canUndoEdit;
    if (id === 'redo') return !canRedoEdit;
    if (id === 'reset') return !editDirty && editHistory === null;
    return false;
  }

  /** A dock button is lit when its mode is on (or the key list is open). */
  function toolActive(id: EditorToolId, mode?: 'edit' | 'remove'): boolean {
    if (mode) return editMode === mode;
    return id === 'keys' && helpOpen;
  }

  const turned = (p: Point, deg: number) => transformPoint(p, { x: 0, y: 0 }, { deg });

  /** A pointer position where the picked ring's numbers live: the photo turned upright by the
   *  trace's straightening angle, about the photo's top-left, as the API turned the ring. */
  function toResultMm(event: { clientX: number; clientY: number }): Point | null {
    const at = toPhotoMm(event);
    return at && turned(at, pickedOutline?.aligned_deg ?? 0);
  }

  /** A pointer position in the result view's own units: photo millimetres. */
  function toPhotoMm(event: { clientX: number; clientY: number }): Point | null {
    return toPicture(event, photoMmW, photoMmH);
  }

  function applyEdit(next: Point[]) {
    editHistory = record(editHistory ?? startHistory(ringBase), next);
    dragPoints = null;
    editError = null;
    queueSave(next);
  }

  function samePoints(a: Point[], b: Point[]): boolean {
    return a.length === b.length && a.every((p, i) => p.x === b[i].x && p.y === b[i].y);
  }

  /** Drop every hand edit: the ring on screen is the traced one again and undo is empty. */
  function clearEdit() {
    cancelSave();
    editHistory = null;
    dragPoints = null;
    pick([]);
    editError = null;
    saveState = 'idle';
  }

  function undoEdit() {
    if (!editHistory) return;
    const h = undo(editHistory);
    if (!h) return;
    keepPick(current(h));
    editHistory = h;
    editError = null;
    queueSave(current(h));
  }

  function redoEdit() {
    if (!editHistory) return;
    const h = redo(editHistory);
    if (!h) return;
    keepPick(current(h));
    editHistory = h;
    editError = null;
    queueSave(current(h));
  }

  /** A stepped-to ring keeps the pick only while its points are the same ones. */
  function keepPick(next: Point[]) {
    pick(next.length === shownPoints.length ? selected : []);
  }

  /** Reset discards the unsaved edits: the ring returns to the last stored ring. */
  function resetEdit() {
    cancelSave();
    editHistory = null;
    dragPoints = null;
    pick([]);
    editError = null;
    saveState = 'idle';
  }

  /** Each side's undo steps, kept while another is shown. */
  const stash: Record<string, History<Point[]> | null> = {};

  /** Put another side in the left pane, saving what is pending on this one first. */
  function show(next: string) {
    if (next === viewing) return;
    void flushSave();
    stash[viewing] = editHistory;
    clearEdit();
    viewing = next;
    editHistory = stash[next] ?? null;
    zoomPhoto = { ...IDENTITY };
    zoomResult = { ...IDENTITY };
  }

  /** A side's edited ring stays with its photo, and the depth is read from it there. */
  async function saveSide(side: string, points: Point[]): Promise<boolean> {
    onshots((s) => {
      const trace = s.traces?.[side];
      if (!trace) return s;
      const i = largestOutline(trace.traced.outlines);
      const outlines = trace.traced.outlines.map((o, k) => (k === i ? { ...o, points } : o));
      return {
        ...s,
        traces: { ...s.traces, [side]: { ...trace, traced: { ...trace.traced, outlines } } },
      };
    });
    return true;
  }

  /** One quiet control swaps the canvas between the traced result and the scale view. */
  function toggleView() {
    view = view === 'result' ? 'photo' : 'result';
  }

  function removeAt(index: number) {
    const next = deletePoint(shownPoints, index);
    if (next) {
      applyEdit(next);
      pick([]);
    } else editError = 'an outline needs at least three points';
  }

  function removePicked() {
    const next = shownPoints.filter((_, i) => !selected.has(i));
    if (next.length < MIN_OUTLINE_POINTS) editError = 'an outline needs at least three points';
    else {
      applyEdit(next);
      pick([]);
    }
  }

  /** What a press on the ring means here: a point to grab, an edge to insert on, or nothing. */
  function pressTargetAt(event: { clientX: number; clientY: number }): PressTarget | null {
    const at = toResultMm(event);
    if (!at) return null;
    const vertexReach = imageLength(EDIT_HIT_PX, shownMmW, wrapWidth, zoom.scale);
    const edgeReach = imageLength(EDIT_EDGE_PX, shownMmW, wrapWidth, zoom.scale);
    const dotReach = editMode === 'edit' ? imageLength(EDIT_DOT_PX, shownMmW, wrapWidth, zoom.scale) : 0;
    return pressTarget(
      shownPoints,
      { x: at.x - editOrigin.x, y: at.y - editOrigin.y },
      vertexReach,
      edgeReach,
      dotReach,
    );
  }

  /** Give a point the keyboard, so the arrows and Delete act on it after a press nearby. */
  function focusPoint(index: number) {
    const el = wrapEl?.querySelector<SVGElement>(`[data-testid="outline-point-${index}"]`);
    el?.focus({ preventScroll: true });
  }

  /**
   * Drag point `index` of `base` from a press. The grab offset keeps the point under the cursor
   * where it was pressed instead of jumping its centre to it; one history entry lands on
   * release. `alwaysCommit` is for an insert: the ring already differs from the one on screen.
   */
  function grabDrag(base: Point[], index: number, grab: Point, alwaysCommit: boolean) {
    pick([index]);
    dragPoints = base;
    const move = (e: PointerEvent) => {
      const q = toResultMm(e);
      if (!q) return;
      dragPoints = movePoint(base, index, {
        x: q.x - editOrigin.x - grab.x,
        y: q.y - editOrigin.y - grab.y,
      });
    };
    const up = () => {
      const final = dragPoints ?? base;
      dragPoints = null;
      if (alwaysCommit || !samePoints(final, base)) applyEdit(final);
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }

  /**
   * One press rule for both modes: a point is grabbed (Remove cuts it), and in Edit mode a
   * press on a midpoint dot or on an edge inserts a point there and starts dragging it at once.
   */
  function beginPointEdit(event: PointerEvent, target: PressTarget) {
    event.preventDefault();
    const at = toResultMm(event);
    const base = shownPoints;
    if (target.kind === 'vertex') {
      pick([target.index]);
      focusPoint(target.index);
      if (editMode === 'remove') {
        removeAt(target.index);
        return;
      }
      const p = base[target.index];
      if (!at || !p) return;
      grabDrag(
        base,
        target.index,
        { x: at.x - editOrigin.x - p.x, y: at.y - editOrigin.y - p.y },
        false,
      );
      return;
    }
    if (editMode !== 'edit') return;
    const next = insertPointOnEdge(base, target.index, target.at);
    grabDrag(
      next,
      target.index + 1,
      { x: at ? at.x - editOrigin.x - target.at.x : 0, y: at ? at.y - editOrigin.y - target.at.y : 0 },
      true,
    );
  }

  /** A press that picks or moves several points; false leaves it to the lone-point editor. */
  function pressGroup(event: PointerEvent, target: PressTarget | null): boolean {
    if (editMode !== 'edit') return false;
    const at = toResultMm(event);
    if (!at) return false;
    const point = { x: at.x - editOrigin.x, y: at.y - editOrigin.y };
    if ((event.target as Element | null)?.closest('.pick-turn')) {
      trackGroup(event, point, 'turn');
      return true;
    }
    if (event.ctrlKey || event.metaKey || event.shiftKey) {
      boxPoints(event, target?.kind === 'vertex' ? target.index : null);
      return true;
    }
    if (selected.size < 2) return false;
    // a picked point, the ring between two of them, or bare space in their box moves them all
    const n = shownPoints.length;
    const held = !target
      ? groupBox?.holds(point)
      : selected.has(target.index) &&
        (target.kind === 'vertex' || selected.has((target.index + 1) % n));
    if (!held) return false;
    trackGroup(event, point, 'move', target?.kind === 'vertex' ? target.index : null);
    return true;
  }

  /** Drag the picked points together, or turn them about their box; one undo step on release.
   *  A plain click on one of them (`lone`) picks just that one. */
  function trackGroup(event: PointerEvent, from: Point, kind: 'move' | 'turn', lone: number | null = null) {
    event.preventDefault();
    const base = shownPoints;
    const centre = groupBox?.centre;
    if (!centre) return;
    const angle = (p: Point) => (Math.atan2(p.y - centre.y, p.x - centre.x) * 180) / Math.PI;
    const turned = pickTurn;
    let moved = false;
    const move = (e: PointerEvent) => {
      const q = toResultMm(e);
      if (!q) return;
      const to = { x: q.x - editOrigin.x, y: q.y - editOrigin.y };
      moved ||= Math.hypot(e.clientX - event.clientX, e.clientY - event.clientY) > 3;
      if (!moved) return;
      let change: Transform = { dx: to.x - from.x, dy: to.y - from.y };
      if (kind === 'turn') {
        const raw = angle(to) - angle(from);
        const deg = e.shiftKey ? Math.round(raw / 15) * 15 : raw;
        change = { deg };
        pickTurn = turned + deg;
      }
      dragPoints = transformPicked(base, selected, centre, change);
    };
    const up = () => {
      const final = dragPoints;
      dragPoints = null;
      if (final) applyEdit(final);
      else if (lone !== null) pick([lone]);
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }

  /** A Ctrl or Shift drag boxes more points into the pick; a click on one adds or drops it.
   *  The box stays level on screen. */
  function boxPoints(event: PointerEvent, under: number | null) {
    event.preventDefault();
    const from = toPhotoMm(event);
    if (!from) return;
    const move = (e: PointerEvent) => {
      const to = toPhotoMm(e);
      if (!to || Math.hypot(e.clientX - event.clientX, e.clientY - event.clientY) <= 3) return;
      marquee = { from, to };
    };
    const up = () => {
      if (marquee) {
        const area = bounds([marquee.from, marquee.to]);
        const inside = shownPoints.flatMap((p, i) => {
          const at = turned({ x: editOrigin.x + p.x, y: editOrigin.y + p.y }, -(pickedOutline?.aligned_deg ?? 0));
          return at.x >= area.minX && at.x <= area.maxX && at.y >= area.minY && at.y <= area.maxY ? [i] : [];
        });
        pick([...selected, ...inside]);
      } else if (under !== null) {
        const next = new Set(selected);
        if (!next.delete(under)) next.add(under);
        pick(next);
      }
      marquee = null;
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }

  /** Run one shortcut; false when it had nothing to act on (the browser keeps the key). */
  function runShortcut(id: PointShortcutId): boolean {
    switch (id) {
      case 'edit':
      case 'remove':
        editMode = id;
        return true;
      case 'all':
        editMode = 'edit';
        pick(shownPoints.keys());
        return true;
      case 'leave':
        if (helpOpen) {
          helpOpen = false;
          return true;
        }
        if (selected.size > 0) {
          pick([]);
          return true;
        }
        if (editMode === 'edit') return false;
        editMode = 'edit';
        return true;
      case 'undo':
        if (!canUndoEdit) return false;
        undoEdit();
        return true;
      case 'redo':
        if (!canRedoEdit) return false;
        redoEdit();
        return true;
      case 'shortcuts':
        helpOpen = !helpOpen;
        return true;
      default:
        return false;
    }
  }

  /**
   * The point editor's keys, all from the one table in `ui/src/lib/shortcuts.ts`: V or A Edit,
   * X Remove, Ctrl+Z Undo, Ctrl+Shift+Z / Ctrl+Y Redo, Delete/Backspace the selected point,
   * Esc back to Edit, arrows nudge the selected point, ? the list. A key typed into a text
   * field is never a shortcut.
   */
  $effect(() => {
    if (!editing || !showResult) return;
    const onkey = (event: KeyboardEvent) => {
      if (isTypingTarget(event.target)) return;
      if (event.key === 'Delete' || event.key === 'Backspace') {
        if (selected.size === 0) return;
        event.preventDefault();
        removePicked();
        return;
      }
      const step = nudgeDelta(event.key, event.shiftKey ? NUDGE_MM_SHIFT : NUDGE_MM);
      if (step) {
        if (selected.size === 0) return;
        event.preventDefault();
        // the arrows move the way they point on screen
        const by = turned(unturnVector({ x: step.dx, y: step.dy }, turn), pickedOutline?.aligned_deg ?? 0);
        applyEdit(transformPicked(shownPoints, selected, { x: 0, y: 0 }, { dx: by.x, dy: by.y }));
        return;
      }
      const id = matchPointShortcut(event);
      if (id && runShortcut(id)) event.preventDefault();
    };
    window.addEventListener('keydown', onkey);
    return () => window.removeEventListener('keydown', onkey);
  });
  function cancelSave() {
    if (saveTimer !== null) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    pendingSave = null;
  }

  /** A committed edit is posted after a short pause, so a nudge burst lands as one save. */
  function queueSave(points: Point[]) {
    pendingSave = points.map((p) => ({ x: p.x, y: p.y }));
    if (saveTimer !== null) clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      saveTimer = null;
      void flushSave();
    }, SAVE_DELAY_MS);
  }

  let inflight: Promise<void> | null = null;

  /** Post the pending ring; returns a promise that settles when the POST does. No Save control:
   *  the hint reports the state and a failure keeps the ring dirty on screen. */
  function flushSave(): Promise<void> {
    if (pendingSave === null) return inflight ?? Promise.resolve();
    const pts = pendingSave;
    pendingSave = null;
    const run = (async () => {
      editBusy = true;
      editError = null;
      saveState = 'saving';
      const front = viewing === 'front';
      if (front) lastPosted = pts;
      try {
        const ok = await (front ? onoutline(pts) : saveSide(viewing, pts));
        if (!ok) {
          lastPosted = null;
          saveState = 'failed';
          editError = 'the outline could not be saved';
        }
      } finally {
        editBusy = false;
        inflight = null;
        if (pendingSave !== null) queueSave(pendingSave);
      }
    })();
    inflight = run;
    return run;
  }

  const handoffBlocked = $derived(
    busy || editBusy || handoffBusy || tracing || smoothing || !!shots.reading,
  );

  /** The one primary button: land any pending edit first, so the bin cuts the ring on screen. */
  async function generateNow() {
    if (handoffBlocked) return;
    handoffBusy = true;
    try {
      if (saveTimer !== null) {
        clearTimeout(saveTimer);
        saveTimer = null;
      }
      await flushSave();
      await oncontinue(toolName.trim(), thickness && thickness > 0 ? thickness : null);
    } finally {
      handoffBusy = false;
    }
  }

</script>

{#snippet topMark()}
  {#if sideUrls.length > 0}
    <!-- depth is matched from this end of the front to this end of a side -->
    {#each marks as { edge, name } (edge)}
      <button
        type="button"
        class={['top-mark', `edge-${shownEdge(edge, turn)}`, !name && 'spare']}
        title={sideOn && name === 'Front' ? 'Move Front to the other side' : `Put ${names[0][0]} on this edge`}
        data-testid="edge-{edge}"
        onclick={() => putMark(edge, name)}>{name ?? '○'}</button>
    {/each}
  {/if}
{/snippet}

<section class="step">
  {#if !uploaded || !photoUrl}
    <p class="muted">Upload a photo first.</p>
  {:else}
    <div class="grid">
      <div class={['pane', sideUrls.length > 0 && 'with-strip']}>
        {#if sideUrls.length > 0}
          <!-- beside the photo, never over it -->
          <div class="strip-column">
            <div class="strip" role="group" aria-label="Photos" data-testid="view-strip">
              {#each [{ view: 'front', url: photoUrl }, ...sideUrls] as item (item.view)}
                <button type="button" aria-pressed={viewing === item.view} onclick={() => show(item.view)} data-testid="view-{item.view}">
                  <img src={item.url} alt="" />
                  <span>{item.view}</span>
                  {#if item.view === 'front'}
                    <StatusMark state={frontState} error={error ?? undefined} />
                  {:else if shotState(shots, item.view)}
                    <StatusMark state={shotState(shots, item.view)} error={shots.errors?.[item.view]} />
                  {/if}
                </button>
              {/each}
            </div>
          </div>
        {/if}
        {#if viewing === 'front' && (busy || tracing)}
          <div class="working" role="status">
            {tracing ? 'Tracing the photo…' : 'Working…'}
            <progress aria-label="Working on the front photo"></progress>
          </div>
        {/if}
        <div class="toolbar">
          <!-- the viewed photo's scale, in the same spot for every photo -->
          {#if viewing === 'front' ? !(traced && correctedUrl) : sheet && !other}
            <div class="modes">
              <button class={pane?.mode === 'sheet' ? 'active' : ''} onclick={() => pickMode('sheet')} data-testid="mode-sheet">
                Paper corners
              </button>
              <button
                class={pane?.mode === 'reference' ? 'active' : ''}
                onclick={() => pickMode('reference')}
                data-testid="mode-reference"
              >
                Caliper measure
              </button>
            </div>
          {/if}
          <div class="zoom">
            <button onclick={zoomOut} disabled={zoom.scale <= 0.5} title="Zoom out" data-testid="zoom-out">−</button>
            <span class="zoom-level" data-testid="zoom-level">{zoomPercent}%</span>
            <button onclick={zoomIn} disabled={zoom.scale >= 20} title="Zoom in" data-testid="zoom-in">+</button>
            <button onclick={resetZoom} disabled={zoom.scale === 1 && !zoom.tx && !zoom.ty} title="Fit" data-testid="zoom-reset">Fit</button>
          </div>
        </div>

        {#if showResult && canvas.traced && canvas.url}
          <div class="canvas-area">
            {#if editing}
              <div class="editor-dock" role="toolbar" aria-label="Point editor" data-testid="editor-dock">
                {#each EDITOR_TOOL_GROUPS as group, gi (gi)}
                  {#if gi > 0}<span class="dock-sep" aria-hidden="true"></span>{/if}
                  <div class="dock-group">
                    {#each group as tool (tool.id)}
                      <button
                        class="dock-btn {toolActive(tool.id, tool.mode) ? 'active' : ''}{tool.iconOnly
                          ? ' icon-only'
                          : ''}"
                        onclick={() => runTool(tool.id)}
                        disabled={toolDisabled(tool.id)}
                        aria-pressed={tool.mode ? editMode === tool.mode : undefined}
                        aria-keyshortcuts={ariaShortcut(tool.chord)}
                        aria-expanded={tool.id === 'keys' ? helpOpen : undefined}
                        title={tool.chord.length > 0 ? `${tool.label} (${chordLabel(tool.chord)})` : tool.label}
                        aria-label={tool.iconOnly ? tool.label : undefined}
                        data-testid={tool.testId}
                      >
                        <Icon name={tool.icon} />
                        {#if !tool.iconOnly}
                          <span>{tool.label}</span>
                          {#if tool.chord.length > 0}<kbd>{chordLabel(tool.chord)}</kbd>{/if}
                        {/if}
                      </button>
                    {/each}
                  </div>
                {/each}
              </div>
            {/if}
            <div class="fit">
            <div
              class="wrap {panning ? 'panning' : ''}"
              bind:this={wrapEl}
              data-testid="corrected-wrap"
              style="--ratio: {ratio(photoMmW, photoMmH)}; cursor: {cursor}"
            >
            <div class="stage" style="transform: {stageTransform(zoom)}">
              <div class="orient" style={orient(photoMmW, photoMmH)}>
              <img src={canvas.url} alt="" draggable="false" data-testid="corrected-img" />
              {#if showMask && canvas.mask}
                <img class="mask" src={canvas.mask} alt="" draggable="false" data-testid="mask-overlay" />
              {/if}
              <svg
                viewBox="0 0 {photoMmW} {photoMmH}"
                preserveAspectRatio="none"
                class="overlay"
              >
                {#each canvas.traced.outlines as o, i (i)}
                  <!-- the API straightens the ring about the photo's corner: turn it back -->
                  <g transform="rotate({-(o.aligned_deg ?? 0)})">
                  {#each ringOf(o) as d, k (k)}
                    <path
                      d={canvas.picked === i && k === 0 && editedPoints ? shownPath : d}
                      class={canvas.picked === i ? 'chosen' : ''}
                      stroke={canvas.picked === i ? '#7ab8ff' : '#ffb74d'}
                      stroke-width={ringStroke * (canvas.picked === i ? 1.2 : 0.8)}
                      fill={canvas.picked === i ? 'rgba(122,184,255,0.10)' : 'none'}
                      data-testid="result-ring-{i}-{k}"
                    />
                  {/each}
                  {#if editing && canvas.picked === i && shownPoints.length > 0}
                    {#each shownPoints as p, k (k)}
                      <circle
                        cx={editOrigin.x + p.x}
                        cy={editOrigin.y + p.y}
                        r={selected.has(k) ? editHr * 1.4 : editHr}
                        class="handle edit-point {editMode === 'remove' ? 'remove' : ''}{selected.has(k)
                          ? ' selected'
                          : ''}"
                        role="slider"
                        tabindex="0"
                        aria-label="outline point {k + 1}"
                        aria-valuenow={Math.round(editOrigin.x + p.x)}
                        aria-valuemin={0}
                        aria-valuemax={Math.round(Math.max(photoMmW, photoMmH))}
                        aria-valuetext="{(editOrigin.x + p.x).toFixed(1)}, {(editOrigin.y + p.y).toFixed(1)} mm"
                        stroke-width={editStroke}
                        onfocus={() => {
                          if (!selected.has(k)) pick([k]);
                        }}
                        data-testid="outline-point-{k}"
                      />
                    {/each}
                    {#each editMidpoints as m, k (k)}
                      <circle
                        cx={editOrigin.x + m.x}
                        cy={editOrigin.y + m.y}
                        r={editHr * 0.62}
                        class="edit-point midpoint"
                        stroke-width={editStroke}
                        aria-hidden="true"
                        data-testid="outline-midpoint-{k}"
                      />
                    {/each}
                    {#if groupBox}
                      <path
                        class="pick-box"
                        d={ringPath(groupBox.corners, editOrigin)}
                        stroke-width={editStroke}
                        data-testid="pick-box"
                      />
                      <g
                        class="handle pick-turn"
                        transform="translate({editOrigin.x + groupBox.handle.x} {editOrigin.y +
                          groupBox.handle.y}) scale({handleScale})"
                        data-testid="pick-turn"
                      >
                        <circle r="10" />
                        <path d="M -3 6 A 7 7 0 1 1 6 -3" />
                      </g>
                    {/if}
                  {/if}
                  </g>
                {/each}
                {#if marquee}
                  <path
                    class="pick-box"
                    d={ringPath([marquee.from, { x: marquee.to.x, y: marquee.from.y }, marquee.to, { x: marquee.from.x, y: marquee.to.y }])}
                    stroke-width={editStroke}
                    data-testid="pick-marquee"
                  />
                {/if}
              </svg>
              </div>
            </div>
            {@render topMark()}
            </div>
            </div>
            {#if editing}
              <p class="muted small edit-hint">
                {shownPoints.length} points · {editHint}
                {#if saveState === 'saving'}· saving…{:else if saveState === 'saved' && !editDirty}· saved{:else if saveState === 'failed'}· not saved{/if}
                {#if pickedOutline && pickedOutline.holes.length > 0}· {pickedOutline.holes.length} hole(s) are not edited here{/if}
              </p>
            {/if}
            {#if editing && helpOpen}
              <div
                class="shortcut-help"
                role="dialog"
                aria-label="Point editor keyboard shortcuts"
                data-testid="shortcut-help"
              >
                <table>
                  <tbody>
                    {#each POINT_SHORTCUTS as s (s.id)}
                      <tr>
                        <th scope="row">
                          {#each s.chords as chord, ci (ci)}
                            {#if ci > 0}<span class="muted"> or </span>{/if}
                            {#each chord as key, ki (ki)}{#if ki > 0}+{/if}<kbd>{key}</kbd>{/each}
                          {/each}
                        </th>
                        <td>{s.label}</td>
                        <td class="muted">{s.description}</td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            {/if}
            {#if editError}
              <p class="error" role="alert" data-testid="edit-error">{editError}</p>
            {/if}
          </div>
        {:else if !pane}
          <img class="untraced" src={sideUrls.find((s) => s.view === viewing)?.url} alt="The {viewing} photo" />
        {:else}
          <div class="fit">
          <div
            class="wrap {panning ? 'panning' : ''}"
            bind:this={wrapEl}
            data-testid="photo-wrap"
            style="--ratio: {ratio(pane.width, pane.height)}"
          >
            <div class="stage" style="transform: {stageTransform(zoom)}">
              <div class="orient" style={orient(pane.width, pane.height)}>
              <img src={pane.url} alt="" draggable="false" />
              <svg
                viewBox="0 0 {pane.width} {pane.height}"
                preserveAspectRatio="none"
                class="overlay"
              >
                {#if pane.mode === 'sheet' && sheetPolygon}
                  <polygon
                    points={sheetPolygon}
                    fill="rgba(122,184,255,0.12)"
                    stroke="#7ab8ff"
                    stroke-width={stroke}
                  />
                  {#each pane.corners as c, i (i)}
                    <circle
                      cx={c.x}
                      cy={c.y}
                      r={hr}
                      class="handle"
                      role="slider"
                      tabindex="0"
                      aria-label="sheet corner {i + 1}"
                      aria-valuenow={Math.round(c.x)}
                      aria-valuemin={0}
                      aria-valuemax={pane.width}
                      aria-valuetext="{Math.round(c.x)}, {Math.round(c.y)} px"
                      stroke-width={handleStroke}
                      onpointerdown={(e) => startDrag(e, { kind: 'corner', index: i })}
                      onkeydown={(e) => nudge(e, { kind: 'corner', index: i })}
                      data-testid="corner-{i}"
                    />
                  {/each}
                {/if}
                {#if pane.mode === 'reference' && pane.start && pane.end}
                  <path d={caliperPath} stroke="#ffb74d" stroke-width={stroke * 1.3} fill="none" />
                  <circle
                    cx={pane.start.x}
                    cy={pane.start.y}
                    r={hr}
                    class="handle ref"
                    role="slider"
                    tabindex="0"
                    aria-label="caliper start"
                    aria-valuenow={Math.round(pane.start.x)}
                    aria-valuemin={0}
                    aria-valuemax={pane.width}
                    aria-valuetext="{Math.round(pane.start.x)}, {Math.round(pane.start.y)} px"
                    stroke-width={handleStroke}
                    onpointerdown={(e) => startDrag(e, { kind: 'ref', which: 'start' })}
                    onkeydown={(e) => nudge(e, { kind: 'ref', which: 'start' })}
                    data-testid="ref-start"
                  />
                  <circle
                    cx={pane.end.x}
                    cy={pane.end.y}
                    r={hr}
                    class="handle ref"
                    role="slider"
                    tabindex="0"
                    aria-label="caliper end"
                    aria-valuenow={Math.round(pane.end.x)}
                    aria-valuemin={0}
                    aria-valuemax={pane.width}
                    aria-valuetext="{Math.round(pane.end.x)}, {Math.round(pane.end.y)} px"
                    stroke-width={handleStroke}
                    onpointerdown={(e) => startDrag(e, { kind: 'ref', which: 'end' })}
                    onkeydown={(e) => nudge(e, { kind: 'ref', which: 'end' })}
                    data-testid="ref-end"
                  />
                {/if}
              </svg>
              </div>
            </div>
            {@render topMark()}
          </div>
          </div>
        {/if}
        {#if viewing !== 'front' && (sheet || other)}
          <div class="side-points">
            <button type="button" onclick={() => setTurn(rotated(turn))} data-testid="turn-rotate">Rotate 90°</button>
            <button type="button" onclick={() => setTurn(flippedAcross(turn))} data-testid="turn-across">Flip left–right</button>
            <button type="button" onclick={() => setTurn(flippedDown(turn))} data-testid="turn-down">Flip top–bottom</button>
            <span class="muted small">
              {endOn
                ? 'The faces around this end. Click the edge that is the front.'
                : 'Top is the same end on every photo, Front the face the front photo shows. Click to move either.'}
            </span>
          </div>
        {/if}
        <p class="muted small note">
          {#if showResult}
            The sheet rectified, the mask laid over the photo · scroll to zoom, drag to pan.
          {:else}
            Scroll to zoom about the cursor · drag the photo to pan · drag a handle to move it, or
            focus it and nudge with the arrow keys (Shift = 10 px).
          {/if}
        </p>
      </div>

      <div class="controls">
        <!-- first and pinned, so it is in reach wherever the settings are scrolled to -->
        <div class="generate-bar">
          <button type="button" class="primary" disabled={generateCount === 0} onclick={generateOutlines} data-testid="generate-sides">
            Generate Traces{generateCount > 1 ? ` (${generateCount})` : ''}
          </button>
          {#if generateWhy}
            <p class="muted small" data-testid="generate-why">{generateWhy}</p>
          {/if}
        </div>
        {#if sheet}
          <details class="sec" open data-testid="sec-side-scale">
            <summary>
              <span class="sec-name">Scale: {viewing} photo</span>
              <span class="sec-val">{other ? 'set' : sheet.scaled ? 'applied' : hasScale(sheet) ? 'ready' : 'needs a length'}</span>
            </summary>
            <div class="sec-body">
              {#if other}
                <button type="button" onclick={redoScale} data-testid="side-redo">Change the scale</button>
              {:else}
                {#if sheet.mode === 'sheet'}
                  <label for="side-paper">Sheet size</label>
                  <select id="side-paper" value={sheet.paper} onchange={(e) => onsheetedit({ paper: e.currentTarget.value })}>
                    {#each PAPERS as p (p.id)}
                      <option value={p.id}>{p.label}</option>
                    {/each}
                  </select>
                  <p class="muted small">Drag the four corners onto the sheet's corners.</p>
                {:else}
                  <label for="side-length">Measured length (mm)</label>
                  <input id="side-length" value={sheet.mm} inputmode="decimal" placeholder="e.g. 150" oninput={(e) => onsheetedit({ mm: e.currentTarget.value })} data-testid="side-length" />
                  <p class="muted small">Drag the two handles onto the ends of the part you measured with a caliper.</p>
                {/if}
                <p class="muted small">Then press Generate Traces above; the points are used as shown.</p>
              {/if}
            </div>
          </details>
        {:else}
        <details class="sec" open={mmPerPx === null || view === 'photo'}>
          <summary>
            <span class="sec-name">Scale</span>
            <span class="sec-val" data-testid="summary-scale">
              {scaleSummary(mmPerPx, session?.sheet ?? null, session?.mode ?? null)}
            </span>
            {#if traced && correctedUrl}
              <button
                class="sec-action"
                onclick={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  toggleView();
                }}
                data-testid="scale-view-toggle"
              >
                {scaleViewLabel(view)}
              </button>
            {/if}
          </summary>
          <div class="sec-body">
            {#if mode === 'sheet'}
              <label for="paper">Sheet size</label>
              <select id="paper" bind:value={paper} data-testid="paper-select">
                {#each PAPERS as p (p.id)}
                  <option value={p.id}>{p.label}</option>
                {/each}
              </select>
              <p class="muted small">
                {uploaded.paper
                  ? `Detected: ${uploaded.paper.toUpperCase()}. Drag the four corners onto the sheet's corners.`
                  : 'No sheet detected — drag the four corners onto the sheet, or use the caliper measure.'}
              </p>
            {:else}
              {#if noPaper}
                <p class="small" role="status" data-testid="no-paper">No paper found. Mark a length you know.</p>
              {/if}
              <label for="ref-length">Measured length (mm)</label>
              <input id="ref-length" bind:value={refLength} inputmode="decimal" placeholder="e.g. 150" data-testid="ref-length" />
              <p class="muted small">Drag the two handles onto the ends of the part you measured with a caliper.</p>
              <p class="span" data-testid="ref-span">
                {#if refSpan !== null}
                  {refSpan.toFixed(1)} px between the handles
                {:else}
                  no span yet
                {/if}
              </p>
            {/if}


            <p class="scale" data-testid="mm-per-px">
              {#if mmPerPx !== null}
                Scale set: {mmPerPx.toFixed(4)} mm/px
                {#if session?.mode === 'sheet' && session.sheet}· {session.sheet.toUpperCase()}{/if}
              {:else}
                Not scaled yet
              {/if}
            </p>
          </div>
        </details>
        {/if}

        <details class="sec" open={(mmPerPx !== null && !traced) || !!error}>
          <summary>
            <span class="sec-name">Trace</span>
            <span class="sec-val" data-testid="summary-trace">
              {traceSummaryLine(traced, scaled)}
            </span>
          </summary>
          <div class="sec-body">
            {#if traced}
              <button
                class="primary"
                onclick={() => mayRedraw() && ontrace(model)}
                disabled={busy || tracing || !scaled}
                data-testid="run-trace"
              >
                {tracing ? 'Tracing…' : 'Trace again'}
              </button>
            {/if}
            <label for="model">Trace model</label>
            <select id="model" value={model} onchange={(e) => onmodel(e.currentTarget.value)} data-testid="model-select">
              {#each MODELS as m (m.id)}
                <option value={m.id}>{m.label}</option>
              {/each}
            </select>
            {#if !traced}
              <p class="muted small">Set the paper corners (or the caliper length), then press Generate Traces.</p>
            {/if}
            {#if traced}
              <p class="trace-status" data-testid="trace-status">
                {traced.model} · {outlineCount} candidate{outlineCount === 1 ? '' : 's'}
                {#if traceMs !== null}· {formatSeconds(traceMs)}{/if}
              </p>
            {/if}
            {#if error}
              <p class="error" role="alert">{error}</p>
            {/if}
          </div>
        </details>

        <details class="sec" open={traced !== null}>
          <summary>
            <span class="sec-name">Outline</span>
            <span class="sec-val" data-testid="summary-outline">
              {outlineSummary(frontOutline, traced !== null)}
            </span>
          </summary>
          <div class="sec-body">
            {#if traced}
              <div class="smoothing">
                <label for="smooth-level">
                  Outline smoothing
                  <span class="value" data-testid="smooth-level-value">{smoothLevelLabel(sliderLevel)}</span>
                </label>
                <input
                  id="smooth-level"
                  type="range"
                  min="0"
                  max="1"
                  step="0.05"
                  value={sliderLevel}
                  disabled={smoothing}
                  oninput={onSliderInput}
                  onchange={onSliderChange}
                  data-testid="smooth-level"
                />
                <p class="muted small">
                  0 keeps every corner the mask gave; 1 rounds the outline most. The cut follows this
                  outline, so calibrate it here.
                </p>
              </div>
              <label class="check">
                <input
                  type="checkbox"
                  checked={symmetrize}
                  disabled={smoothing}
                  onchange={(e) => {
                    if (mayRedraw()) onsymmetry(e.currentTarget.checked);
                    else e.currentTarget.checked = symmetrize;
                  }}
                  data-testid="symmetrize"
                /> enforce symmetry
                {#if symmetrize && chosenSymmetry}
                  <span class="muted small symmetry-score" data-testid="symmetry-score">
                    symmetry {symmetryPercent(chosenSymmetry.score)}
                  </span>
                {/if}
              </label>
              <p class="muted small">
                for a symmetric tool (pliers, scissors, wrenches): fits the mirror axis, averages the
                two halves and mirrors them. One-sided details are smoothed away.
              </p>
              {#if pickedOutline}
                <p class="muted small" data-testid="aligned-note">{alignedNote(pickedOutline.aligned_deg)}</p>
              {/if}
              {#if maskUrl}
                <label class="check">
                  <input type="checkbox" bind:checked={showMask} data-testid="mask-toggle" /> show the mask overlay
                </label>
              {/if}
              {#if traced.outlines.length === 0}
                <p class="muted small">The model found nothing — try the other model.</p>
              {:else if showCandidatePicker(traced.outlines.length)}
                <div class="candidates" bind:this={listEl}>
                  <span class="group-label">Pick the tool outline</span>
                  <ul>
                    {#each traced.outlines as o, i (i)}
                      <li>
                        <button
                          class={picked === i ? 'picked' : ''}
                          aria-pressed={picked === i}
                          onclick={() => onpick(i)}
                          data-testid="candidate-{i}"
                        >
                          <span>{o.width_mm.toFixed(1)} × {o.height_mm.toFixed(1)} mm</span>
                          <span class="muted">
                            {o.points.length} pts{o.holes.length > 0 ? ` · ${o.holes.length} hole(s)` : ''}{picked === i ? ' ✓' : ''}
                          </span>
                        </button>
                      </li>
                    {/each}
                  </ul>
                </div>
              {/if}
            {:else}
              <p class="muted small">
                Set the scale, then the trace lands here: smoothing, symmetry, the mask toggle and the
                outline candidates.
              </p>
            {/if}
          </div>
        </details>

        <details class="sec" open data-testid="sec-photos">
          <summary><span class="sec-name">Photos (additional sides)</span></summary>
          <div class="sec-body">
            <ToolPhotos bind:this={photos} {shots} outline={frontPoints} {model} {onshots} onshow={show} />
          </div>
        </details>

        {#if traced && frontOutline && frontPoints.length > 2}
          <details class="sec" data-testid="sec-section" bind:open={sectionOpen}>
            <summary>
              <span class="sec-name">Cross section (+)</span>
              <span class="sec-val">{shots.section ? 'tuned' : 'best guess'}</span>
            </summary>
            {#if sectionOpen}
              <div class="sec-body">
                <SectionEditor
                  outline={frontPoints}
                  guess={sectionGuess}
                  smooth={sectionSmooth}
                  traced={sectionTraced}
                  photos={backdrops(shots, frontPoints)}
                  value={shots.section ?? null}
                  onchange={(next) => onshots((s) => ({ ...s, section: next === sectionGuess ? undefined : (next ?? undefined) }))}
                  photo={correctedUrl
                    ? {
                        url: correctedUrl,
                        width: traced.photo_mm[0],
                        height: traced.photo_mm[1],
                        transform: `translate(${-frontOutline.origin_mm[0]} ${-frontOutline.origin_mm[1]}) rotate(${frontOutline.aligned_deg ?? 0})`,
                      }
                    : undefined}
                />
              </div>
            {/if}
          </details>
        {/if}

        {#if pickedOutline && row}
          <div class="save-as">
            <label for="tool-name">Name</label>
            <input id="tool-name" bind:value={toolName} placeholder={suggestedName ?? 'tool 1, 2, …'} data-testid="tool-name" />
            <label for="tool-thickness">Thickness (mm)</label>
            <input
              id="tool-thickness"
              type="number"
              min="0.1"
              step="0.1"
              bind:value={thickness}
              placeholder="optional"
              data-testid="tool-thickness"
            />
          </div>
          <p class="muted small">A thickness sets the pocket depth, and it can't be changed later.</p>
          <div class="action-row" data-testid="outline-actions">
            <button
              class="cta-primary"
              onclick={generateNow}
              disabled={handoffBlocked}
              data-testid="to-bin"
            >
              {busy || editBusy || handoffBusy ? 'Working…' : 'Generate bin →'}
            </button>
          </div>
        {/if}
      </div>
    </div>
  {/if}
</section>

<style>
  .step {
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 1rem;
    background: var(--panel);
  }
  .muted {
    color: var(--muted);
  }
  .save-as {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.4rem 0.6rem;
    align-items: center;
    margin-top: 0.75rem;
  }
  .save-as label {
    margin: 0;
  }
  .smoothing {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    margin: 0.5rem 0 0.25rem;
  }
  .smoothing label {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    font-size: 0.85rem;
    color: var(--muted);
  }
  .smoothing .value {
    color: var(--text);
    font-variant-numeric: tabular-nums;
    font-family: ui-monospace, monospace;
  }
  .smoothing input[type='range'] {
    width: 100%;
    accent-color: var(--accent);
  }
  .small {
    font-size: 0.82rem;
    margin: 0;
  }
  .note {
    margin-top: 0.35rem;
  }
  .grid {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(220px, 1fr);
    gap: 1rem;
    align-items: start;
  }
  .pane {
    min-width: 0;
    position: relative;
  }
  .pane.with-strip {
    padding-right: 5.5rem;
  }
  .strip-column {
    position: absolute;
    top: 0;
    bottom: 0;
    right: 0;
    width: 5rem;
  }
  .strip {
    position: sticky;
    top: 0.5rem;
    display: grid;
    gap: 0.5rem;
  }
  .strip button {
    position: relative;
    display: grid;
    gap: 0.2rem;
    padding: 0.25rem;
    text-transform: capitalize;
    font-size: var(--text-xs);
  }
  .strip button[aria-pressed='true'] {
    border-color: var(--accent);
    color: var(--accent);
  }
  .strip img {
    width: 100%;
    height: 3.5rem;
    object-fit: contain;
  }
  .orient {
    position: absolute;
    left: 50%;
    top: 50%;
  }
  .top-mark {
    position: absolute;
    z-index: 1;
    line-height: 1.4;
    padding: 0.1rem 0.5rem;
    font-size: var(--text-xs);
    border-color: var(--accent);
    color: var(--accent);
    background: var(--elevated);
  }
  /* the other edges: where the mark can be put */
  .top-mark.spare {
    opacity: 0.55;
  }
  .top-mark.edge-0,
  .top-mark.edge-2 {
    left: 50%;
    transform: translateX(-50%);
  }
  .top-mark.edge-1,
  .top-mark.edge-3 {
    top: 50%;
    transform: translateY(-50%);
  }
  .top-mark.edge-0 {
    top: 0.3rem;
  }
  .top-mark.edge-1 {
    right: 0.3rem;
  }
  .top-mark.edge-2 {
    bottom: 0.3rem;
  }
  .top-mark.edge-3 {
    left: 0.3rem;
  }
  .side-points {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }
  .working {
    font-size: var(--text-xs);
    color: var(--muted);
  }
  .untraced {
    max-width: 100%;
    max-height: 70dvh;
  }
  .toolbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.5rem;
    flex-wrap: wrap;
  }
  .modes,
  .zoom {
    display: flex;
    align-items: center;
    gap: 0.4rem;
  }
  /* The toolbar's only child post-trace: keep the zoom cluster at the right edge. */
  .zoom {
    margin-left: auto;
  }
  .modes button.active {
    border-color: var(--accent);
    color: var(--accent);
  }
  .zoom-level {
    min-width: 3.2rem;
    text-align: center;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    font-size: 0.85rem;
  }
  /* the picture keeps its shape, and on a narrow screen never outgrows it */
  .wrap {
    aspect-ratio: var(--ratio);
    width: min(100%, calc(70dvh * var(--ratio)));
    margin-inline: auto;
    position: relative;
    line-height: 0;
    border: 1px solid var(--line);
    border-radius: 6px;
    overflow: hidden;
    user-select: none;
    touch-action: none;
    cursor: grab;
  }
  .wrap.panning {
    cursor: grabbing;
  }
  .stage {
    position: absolute;
    inset: 0;
    transform-origin: 0 0;
  }
  .stage img {
    width: 100%;
    height: 100%;
    display: block;
  }
  .stage img.mask {
    position: absolute;
    inset: 0;
    opacity: 0.55;
    pointer-events: none;
  }
  .overlay {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .overlay path {
    fill: none;
  }
  .overlay path.chosen {
    fill: rgba(122, 184, 255, 0.1);
  }
  .trace-status {
    color: var(--accent);
    font-variant-numeric: tabular-nums;
    font-size: 0.82rem;
    margin: 0.1rem 0 0;
  }
  .candidates {
    margin-top: 0.25rem;
  }
  .group-label {
    display: block;
    color: var(--muted);
    font-size: 0.85rem;
  }
  .candidates ul {
    margin-top: 0.25rem;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    color: var(--text);
    margin: 0;
    font-size: 0.85rem;
  }
  .check input {
    width: auto;
  }
  .handle {
    fill: rgba(122, 184, 255, 0.55);
    stroke: #fff;
    cursor: grab;
  }
  .handle.ref {
    fill: var(--node);
    stroke: var(--node-edge);
  }
  .handle:focus {
    outline: none;
    stroke: var(--accent);
  }
  /* Existing vertices: a neutral slate fill with a light ring, so the node never competes
     with the photo's own colours. Green means "a point can be created here", red "this one
     can be removed" — the two colours the app uses nowhere else on the canvas. */
  .edit-point {
    fill: var(--node);
    stroke: var(--node-edge);
    /* the wrap's cursor names the action; .handle's grab must not override it here */
    cursor: inherit;
  }
  .edit-point.remove {
    fill: var(--node-remove);
    stroke: var(--node-edge);
  }
  .edit-point.selected {
    fill: var(--node-selected);
    stroke: var(--accent);
  }
  .pick-box {
    fill: none;
    stroke: var(--accent);
    stroke-dasharray: 4 3;
    pointer-events: none;
  }
  .pick-turn circle {
    fill: var(--elevated);
    stroke: var(--accent);
    stroke-width: 1.5;
  }
  .pick-turn path {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2;
    stroke-linecap: round;
  }
  .edit-point.midpoint {
    fill: var(--node-create);
    stroke: var(--node);
    pointer-events: none;
  }
  .canvas-area {
    position: relative;
  }
  /* The point editor's dock: centred over the canvas, Tracefinity-style: icon + label + key
     badge per button, grouped modes | history | utility, active = accent-muted pill. */
  .editor-dock {
    position: absolute;
    top: 0.6rem;
    left: 0;
    right: 0;
    margin-inline: auto;
    width: max-content;
    max-width: calc(100% - 1rem);
    z-index: 5;
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 3px;
    background: color-mix(in srgb, var(--panel) 92%, transparent);
    border: 1px solid var(--line-2);
    border-radius: 9px;
    backdrop-filter: blur(10px);
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.45);
    flex-wrap: wrap;
    justify-content: center;
  }
  .dock-group {
    display: flex;
    align-items: center;
    gap: 1px;
  }
  .dock-sep {
    width: 1px;
    height: 18px;
    background: var(--line-2);
    margin: 0 3px;
  }
  .dock-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 8px;
    font-size: 11px;
    font-weight: 500;
    line-height: 1.2;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 7px;
    color: var(--muted);
    white-space: nowrap;
  }
  .dock-btn:hover:not(:disabled) {
    color: var(--text);
    background: var(--elevated);
    border-color: transparent;
  }
  .dock-btn.active {
    background: var(--accent-muted);
    color: var(--accent);
  }
  .dock-btn:disabled {
    opacity: 0.55;
    cursor: default;
  }
  .dock-btn:disabled kbd {
    color: var(--muted);
  }
  .dock-btn.icon-only {
    padding: 5px 6px;
  }
  .dock-btn kbd {
    font-family: ui-monospace, monospace;
    font-size: 9px;
    line-height: 1;
    padding: 2px 4px;
    border-radius: 4px;
    background: var(--glass);
    border: 1px solid var(--line);
    color: var(--dim);
  }
  .dock-btn.active kbd {
    color: var(--accent);
    border-color: color-mix(in srgb, var(--accent) 35%, transparent);
    background: var(--accent-muted);
  }
  .edit-hint {
    margin: 0.4rem 0 0.2rem;
  }
  .shortcut-help {
    border: 1px solid var(--line);
    border-radius: 6px;
    padding: 0.35rem 0.6rem;
    margin: 0.4rem 0 0.2rem;
  }
  .shortcut-help table {
    border-collapse: collapse;
    width: 100%;
    font-size: 0.82rem;
  }
  .shortcut-help th,
  .shortcut-help td {
    text-align: left;
    padding: 0.12rem 0.5rem 0.12rem 0;
    vertical-align: baseline;
    font-weight: 400;
  }
  .shortcut-help kbd {
    border: 1px solid var(--line);
    border-radius: 4px;
    padding: 0 0.3rem;
    font-family: ui-monospace, monospace;
    font-size: 0.78rem;
    white-space: nowrap;
  }
  .controls {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }
  .generate-bar {
    position: sticky;
    top: 0;
    z-index: 6;
    display: grid;
    gap: 0.2rem;
    padding-bottom: 0.4rem;
    background: var(--panel);
  }
  .generate-bar p {
    margin: 0;
  }
  .sec {
    border-top: 1px solid var(--line);
    padding: 0.55rem 0 0.15rem;
  }
  .sec > summary {
    display: flex;
    align-items: baseline;
    gap: 0.4rem;
    cursor: pointer;
    list-style: none;
  }
  .sec > summary::-webkit-details-marker {
    display: none;
  }
  .sec > summary::before {
    content: '▸';
    color: var(--muted);
    font-size: 0.7rem;
  }
  .sec[open] > summary::before {
    content: '▾';
  }
  .sec-name {
    font-weight: 600;
  }
  .sec-val {
    margin-left: auto;
    color: var(--muted);
    font-family: ui-monospace, monospace;
    font-variant-numeric: tabular-nums;
    font-size: 0.78rem;
    text-align: right;
  }
  .sec-body {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    padding-top: 0.55rem;
  }
  /* A quiet section-level action in the summary row; the click must not also toggle the
     <details> (preventDefault + stopPropagation on the button's handler). */
  .sec-action {
    flex: none;
    padding: 0.1rem 0.45rem;
    font-size: 0.74rem;
    line-height: 1.3;
    white-space: nowrap;
  }
  .action-row {
    display: flex;
    gap: 0.4rem;
    border-top: 1px solid var(--line);
    padding-top: 0.6rem;
    margin-top: 0.2rem;
  }
  .action-row button {
    flex: 1;
    white-space: nowrap;
  }
  .cta-primary:not(:disabled) {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-ink);
    font-weight: 600;
  }
  .cta-primary:hover:not(:disabled) {
    background: var(--accent-hover);
  }
  .controls select {
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line);
    border-radius: 6px;
    padding: 0.35rem 0.5rem;
    font: inherit;
  }
  .primary:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
  }
  .span {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    font-size: 0.82rem;
    margin: 0;
  }
  .scale {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    margin: 0.25rem 0 0;
    font-size: 0.9rem;
  }
  .error {
    color: var(--danger);
    margin: 0.25rem 0 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }
  ul button {
    width: 100%;
    display: flex;
    justify-content: space-between;
    gap: 0.5rem;
    text-align: left;
  }
  ul button.picked {
    background: var(--elevated);
    border-color: var(--line-2);
  }
  @media (max-width: 900px) {
    .grid {
      grid-template-columns: 1fr;
    }
  }
  /* With room for both columns the step fills the screen below the header: the photo stays put,
     sized to what is left, and only the settings beside it scroll. */
  @media (min-width: 901px) and (min-height: 521px) {
    .grid {
      height: calc(100dvh - 7.5rem);
      grid-template-rows: minmax(0, 1fr);
      align-items: stretch;
    }
    .pane,
    .canvas-area {
      display: flex;
      flex-direction: column;
      min-height: 0;
    }
    .pane {
      overflow-y: auto;
    }
    .canvas-area {
      flex: 1 0 auto;
    }
    .fit {
      flex: 1 1 0;
      min-height: 14rem;
      container-type: size;
    }
    .wrap {
      width: min(100%, calc(100cqh * var(--ratio)));
    }
    .strip-column,
    .controls {
      overflow-y: auto;
      min-height: 0;
    }
    .controls {
      padding-right: 0.5rem;
    }
  }
</style>

<script lang="ts">
  import { untrack } from 'svelte';
  import { realId, type Cut, type Placement, type Point, type Label } from '../lib/api';
  import { outlineBox } from '../lib/outline';
  import {
    GRID_PITCH_MM,
    channelHalfExtent,
    clampPlacement,
    clipToInterior,
    cutInToolFrame,
    cutOnPlane,
    dragPlacement,
    gridMm,
    interiorBounds,
    normaliseDegrees,
    outlineCentre,
    panPlane,
    placedPoints,
    planeAnchor,
    planeCursor,
    placementFrame,
    placedPoint,
    alignLines,
    alignSnap,
    ringAt,
    ringsOverlap,
    snapAngleTo,
    type AlignLine,
    planeViewBox,
    snapCutCentre,
    snapShift,
    snapTurn,
    type Grid,
    type Interior,
    type PlaneTarget,
  } from '../lib/layout';
  import { cutFootprint, type HoleShape } from '../lib/holeShape';
  import { ringPath } from '../lib/trace';
  import {
    IDENTITY,
    MAX_ZOOM,
    MIN_ZOOM,
    ZOOM_STEP,
    zoomAbout,
    zoomTo,
    type ZoomState,
  } from '../lib/zoom';
  import {
    fingerHoleAt,
    nudgeChannel,
    pocketAtPoint,
    nudgePlacement,
    snapAndClampChannel,
  } from '../lib/layoutState';
  import { forget, prune, rememberMove, rememberNudge, type Prev } from '../lib/reset';
  import {
    allKeys,
    bounds,
    describe,
    holdInside,
    limitScale,
    originalSize,
    regroup,
    removeItems,
    shiftInside,
    toggleKey,
    transformItems,
    transformPoint,
    withGroups,
    type Picked,
    type PlaneItems,
    type SelectAction,
    type Transform,
  } from '../lib/selection';

  /**
   * The 2D layout plane: the bin's grid drawn to scale, every placed tool as its own pocket
   * outline, dragged by its pocket, with a turn handle on the picked one.
   * Dragging or turning emits the new placement; the parent posts it and the 3D pane follows.
   * No size, inset or clearance rule is computed here — the grid and the inset come from the
   * API's headers and the pocket is the tool's traced outline drawn where the placement says.
   */
  let {
    grid,
    placements,
    tools,
    insetMm = 0,
    interior = null,
    pocketRings = new Map(),
    snapStep = 0,
    busy = false,
    collide = true,
    onplace,
    onnudge,
    channels = [],
    labels = [],
    onchannel,
    onlabel,
    onitems,
    onaddmenu,
    align = true,
    bounded = false,
    activeId,
    onpick,
    holes = new Map(),
    onholes,
  }: {
    grid: Grid;
    placements: Placement[];
    /** The interior rect the API clipped to: the keep-out drawn, and the ring every drawn
     *  pocket and channel is clipped to. Falls back to the grid shrunk by `insetMm`. */
    interior?: Interior | null;
    /** The rings the API cut, by tool id, with the placement each was cut for: the pocket
     *  drawn is the pocket cut (outline + clearance, clipped), moved to the preview. */
    pocketRings?: Map<number, { ring: Point[]; margin: Point[]; at: Placement }>;
    /** Bin-level finger channels, drawn as their footprints on the plane. */
    channels?: Cut[];
    labels?: Label[];
    /** The stored tools by id: their outlines feed the drawn pockets. */
    tools: Map<number, Point[]>;
    /** The interior inset the API reported: the keep-out a pocket must stay inside, mm. */
    insetMm?: number;
    /** Snap a dropped pocket to this step in mm; 0 leaves it where it was released. */
    snapStep?: number;
    busy?: boolean;
    /** A dragged tool stops at another tool's margin band. */
    collide?: boolean;
    /** A new placement; the grid it belonged to travels with a reset so the restore is exact. */
    onplace: (placement: Placement) => void;
    /** An arrow-key nudge: the parent coalesces a burst into one request. */
    onnudge?: (placement: Placement) => void;
    /** A channel moved (drag or arrow key): the next channel list. */
    onchannel?: (channels: Cut[]) => void;
    /** Open the right-click menu at a point on the plane. */
    onaddmenu: (point: Point, event: MouseEvent, picked: Picked) => void;
    /** Whether drags and resizes show alignment guides and snap to them; Alt skips one drag. */
    align?: boolean;
    /** Measure the usable area inside the margin instead of the whole bin. */
    bounded?: boolean;
    /** Each tool's finger holes, in its own outline's frame. */
    holes?: Map<number, Cut[]>;
    /** The next hole list for a tool. */
    onholes?: (toolId: number, holes: Cut[]) => void;
    onlabel?: (labels: Label[]) => void;
    /** A change to several items at once; `refit` when they no longer fit the grid. */
    onitems?: (next: PlaneItems, refit: boolean) => void;
    /** The drawer's tool, and the word back when another is picked here. */
    activeId?: number;
    onpick?: (toolId: number) => void;
  } = $props();

  const { width, height } = $derived(gridMm(grid));
  const inner = $derived(interior ?? interiorBounds(grid, insetMm));
  // The viewBox is the bin in millimetres plus a small margin so handles and the grid's numbers
  // are reachable; the zoom shows part of that box (see `planeViewBox`).
  let planeW = $state(0);
  let planeH = $state(0);
  /** Screen pixels: the grid numbers' size, the room they take and the toolbar over the plane. */
  const [TEXT_PX, ROOM_PX, BAR_PX] = [11, 40, 56];
  const roomScale = $derived(Math.min((planeW - 2 * ROOM_PX) / width, (planeH - BAR_PX - 2 * ROOM_PX) / height));
  const pad = $derived(roomScale > 0 ? Math.max(8, ROOM_PX / roomScale) : 8);
  const box = $derived({ x: -pad, y: -pad, w: width + pad * 2, h: height + pad * 2 });
  /** The plane's zoom: the wheel zooms about the cursor, a drag on the floor pans, the buttons
   *  step about the centre. The trace editor's ZoomState, in millimetres over the base box:
   *  1 is the fit view. */
  let zoom = $state<ZoomState>({ ...IDENTITY });
  let panning = $state(false);
  let planeEl: HTMLDivElement | null = null;
  const viewBox = $derived(planeViewBox(zoom, box));
  const zoomPercent = $derived(Math.round(zoom.scale * 100));
  /** The numbers' size in mm, so they read the same on screen at every zoom and bin size. */
  const textMm = $derived(
    TEXT_PX / (zoom.scale * (planeW > 0 ? Math.min(planeW / box.w, (planeH - BAR_PX) / box.h) : 4)),
  );
  /** The visible corner and far edge, which the numbers stay inside when zoomed. */
  const inView = $derived.by(() => {
    const [x, y, , h] = viewBox.split(' ').map(Number);
    return { x, y, bottom: y + h };
  });
  /** Where the margin's line of text stands: above the bin, or at the view's top left. */
  const marginFoot = $derived(Math.max(-textMm, inView.y + textMm * 2));
  const marginLeft = $derived(Math.max(inner.minX + 1.5, inView.x + textMm * 3));
  // A new grid is a new bin: back to the fit view.
  $effect(() => {
    void width;
    void height;
    zoom = { ...IDENTITY };
  });

  /** Grid lines every cell from `from`, ending on `to`: the whole bin, or the area inside the
   *  margin. A line's number is its distance from the first. */
  function gridLines(from: number, to: number): number[] {
    const count = Math.max(Math.ceil((to - from) / GRID_PITCH_MM - 1e-6), 0);
    return [...Array.from({ length: count }, (_, i) => from + i * GRID_PITCH_MM), to];
  }
  const vLines = $derived(bounded ? gridLines(inner.minX, inner.maxX) : gridLines(0, width));
  const hLines = $derived(bounded ? gridLines(inner.minY, inner.maxY) : gridLines(0, height));
  /** What a drop is moved by to sit on the drawn grid and the margin's lines. */
  function onGrid(points: Point[]) {
    if (!points.length) return { dx: 0, dy: 0 };
    const b = bounds(points);
    return {
      dx: snapShift(b.minX, b.maxX, [...vLines, inner.minX, inner.maxX], snapStep),
      dy: snapShift(b.minY, b.maxY, [...hLines, inner.minY, inner.maxY], snapStep),
    };
  }

  let svg: SVGSVGElement | null = null;
  /** A pointer position in the plane's millimetres (the viewBox frame). */
  let dragging = $state<{ toolId: number; start: Point; startPlacement: Placement } | null>(null);
  let dragPreview = $state<Placement | null>(null);
  /** The alignment guides the last drag or turn lined up on (Ctrl). */
  let alignGuides = $state<AlignLine[]>([]);
  /** A turn drag: the tool, its centre, the pointer at the start and the rotation it began at.
   *  `moved` separates a drag from a click, which does nothing. */
  let rotating = $state<{
    toolId: number;
    centre: Point;
    startPt: Point;
    startAngle: number;
    base: number;
    moved: boolean;
  } | null>(null);
  let rotPreview = $state<Placement | null>(null);
  type HoleTarget = { toolId: number | null; index: number };

  /** A hole drag or turn: its target, the pointer start and the cut at the start.
   *  `moved` separates a drag from a click. */
  let dragChannel = $state<{
    target: HoleTarget;
    start: Point;
    startCut: Cut;
    turn: boolean;
    moved: boolean;
  } | null>(null);
  let dragLabel = $state<{ index: number; start: Point; startLabel: Label } | null>(null);
  let labelPreview = $state<Label | null>(null);
  let rotatingLabel = $state<{
    index: number;
    centre: Point;
    startPt: Point;
    startAngle: number;
    base: number;
    moved: boolean;
  } | null>(null);
  let labelRotPreview = $state<Label | null>(null);
  let channelPreview = $state<Cut | null>(null);
  /** The element the pointer is over, read from the same markup a press hits. */
  let hover = $state<PlaneTarget>(null);
  /** Where each element was before its last move, so a reset can put it back. */
  let lastTools = $state<Prev<Placement>>({});
  let lastChannels = $state<Prev<Cut>>({});
  let lastLabels = $state<Prev<Label>>({});
  let previousChannelCount = 0;
  /** When each element was last nudged, so a burst of nudges remembers one start position. */
  const nudgedAt: Record<string, number> = {};
  /** The picked items' keys (see `lib/selection.ts`). */
  let selected = $state.raw(new Set<string>());
  /** A tool's own finger hole, picked on its own: picking the tool does not pick its holes. */
  let pickedHole = $state('');
  /** A group move, or a turn or resize from the selection's handles. */
  let gesture = $state.raw<{
    kind: 'move' | 'turn' | 'size';
    start: Point;
    centre: Point;
    points: Point[];
    pad: Point;
    walls: Point[];
  } | null>(null);
  let change = $state.raw<Transform>({});
  /** A Shift drag on the floor: the box that picks what it touches. */
  let marquee = $state.raw<{ from: Point; to: Point } | null>(null);
  /** The press that may turn out to be a click: `drop` is a Shift click on a picked item. */
  let press: { x: number; y: number; key: string | null; floor: boolean; add: boolean; drop: boolean } | null = null;
  // A drag wins over the target, and a generating bin promises nothing (busy -> default).
  const cursor = $derived(
    panning
      ? 'grabbing'
      : planeCursor(
          hover,
          dragging !== null || dragChannel !== null || rotating !== null || gesture?.kind === 'move',
          busy,
        ),
  );

  function hoverAt(e: PointerEvent) {
    const el = e.target as Element | null;
    const role = el?.closest('[data-plane-role]')?.getAttribute('data-plane-role');
    hover =
      role === 'pocket' ||
      role === 'rotate' ||
      role === 'remove' ||
      role === 'reset' ||
      role === 'channel'
        ? role
        : null;
  }

  const board = $derived<PlaneItems>({ placements, channels, labels });
  const view = $derived(
    gesture ? transformItems(board, selected, gesture.centre, change, tools) : board,
  );

  // Keys of channels and labels are list positions, so a longer or shorter board starts over.
  // Derived, so a new list of the same length (a move, a rebuild) keeps the selection.
  // Either way the drawer's tool ends up picked, so the list and the plane agree.
  const counts = $derived(`${placements.length} ${channels.length} ${labels.length}`);
  let counted = '';
  $effect(() => {
    const id = activeId;
    const now = counts;
    untrack(() => {
      const held = [...selected].some((k) => k[0] === 't' && realId(Number(k.slice(1))) === id);
      if (now !== counted || !held) selected = withGroups(board, [`t${id}`]);
      counted = now;
    });
  });

  const shown = $derived(
    view.placements.map((p) => {
      if (dragging && dragging.toolId === p.tool_id && dragPreview) return dragPreview;
      if (rotating && rotating.toolId === p.tool_id && rotPreview) return rotPreview;
      return p;
    }),
  );
  // Every placed tool's drawn geometry, computed once per change (a draw-time const tag is
  // deprecated in runes mode).
  const items = $derived(
    shown.map((p) => {
      const outline = tools.get(p.tool_id) ?? [];
      // the ring the API cut for this tool, moved to where the plane draws it; the traced
      // outline is the fallback until an answer has arrived
      const r = pocketRings.get(p.tool_id);
      const pts = r && r.ring.length >= 3 ? ringAt(r.ring, r.at, p) : placedPoints(outline, p);
      // the tool's margin band: the ring the API keeps clear around it, moved with the preview
      const margin = r && r.margin.length >= 3 ? ringAt(r.margin, r.at, p) : [];
      // while it turns or resizes, show the whole shape: the bin fits it on release
      const loose = rotating?.toolId === p.tool_id || !!gesture;
      const clip = loose ? pts : clipToInterior(pts, inner);
      return { p, pts, margin, frame: placementFrame(outline, p), clip, c: outlineCentre(pts) };
    }),
  );

  function toMm(e: { clientX: number; clientY: number }): Point {
    if (!svg) return { x: 0, y: 0 };
    const pt = svg.createSVGPoint();
    pt.x = e.clientX;
    pt.y = e.clientY;
    const m = svg.getScreenCTM();
    if (!m) return { x: 0, y: 0 };
    const p = pt.matrixTransform(m.inverse());
    return { x: p.x, y: p.y };
  }

  /** A placement kept where its margin band stays inside the walls. */
  function held(p: Placement): Placement {
    const r = pocketRings.get(p.tool_id);
    return r && r.margin.length >= 3 ? holdInside(p, r.margin, r.at, inner) : p;
  }

  /** A tool's handles — its finger hole centres — in the layout frame. */
  function handles(toolId: number, p: Placement): Point[] {
    const outline = tools.get(toolId) ?? [];
    return (holes.get(toolId) ?? []).map((h) => placedPoint(h, outline, p));
  }

  /** A snap that leaves a Shift-locked axis, and its guide, as the lock put them. */
  function besideLock(lock: AlignLine[], snap: ReturnType<typeof alignSnap>) {
    const free = (axis: string) => !lock.some((l) => l.axis === axis);
    return {
      dx: free('x') ? snap.dx : 0,
      dy: free('y') ? snap.dy : 0,
      guides: [...lock, ...snap.guides.filter((l) => free(l.axis))],
    };
  }

  /** Every line the moving items can line up with: the other tools' centres, edges and
   *  handles, the channels' and labels' centres and the bin's interior edges and centre. */
  function alignTargets(skip: Set<string>): AlignLine[] {
    if (!align) return [];
    const out: AlignLine[] = [
      ...alignLines(
        [
          { x: inner.minX, y: inner.minY },
          { x: inner.maxX, y: inner.minY },
          { x: inner.maxX, y: inner.maxY },
          { x: inner.minX, y: inner.maxY },
        ],
        [],
      ),
    ];
    for (const it of items) {
      if (skip.has(`t${it.p.tool_id}`)) continue;
      out.push(...alignLines(it.pts, handles(it.p.tool_id, it.p)));
    }
    channels.forEach((c, i) => {
      // a channel pinned to a moving tool rides it, so it is no landmark either
      if (!skip.has(`c${i}`) && !skip.has(`t${c.pinned_to}`)) {
        out.push({ axis: 'x', v: c.x }, { axis: 'y', v: c.y });
      }
    });
    labels.forEach((l, i) => {
      if (!skip.has(`l${i}`)) out.push({ axis: 'x', v: l.x_mm }, { axis: 'y', v: l.y_mm });
    });
    return out;
  }

  function startDrag(e: PointerEvent, placement: Placement) {
    if (busy || gesture || e.button !== 0) return;
    e.preventDefault();
    (e.currentTarget as SVGElement).focus?.();
    (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
    dragging = {
      toolId: placement.tool_id,
      start: toMm(e),
      startPlacement: placement,
    };
    dragPreview = placement;
  }

  /** The pointer's bearing around a centre, degrees from +x (y down, clockwise positive). */
  function angleOf(pt: Point, c: Point): number {
    return (Math.atan2(pt.y - c.y, pt.x - c.x) * 180) / Math.PI;
  }

  function startRotate(e: PointerEvent, p: Placement) {
    if (busy || e.button !== 0) return;
    e.preventDefault();
    (e.currentTarget as SVGElement).focus?.();
    (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
    const centre = { x: p.x_mm, y: p.y_mm };
    const pt = toMm(e);
    rotating = {
      toolId: p.tool_id,
      centre,
      startPt: pt,
      startAngle: angleOf(pt, centre),
      base: p.rotation_deg,
      moved: false,
    };
    rotPreview = p;
  }

  /** A turn drag: any angle, snapped to a quarter turn within the window (Shift keeps it raw). */
  function moveRotate(e: PointerEvent) {
    const r = rotating;
    if (!r) return;
    const pt = toMm(e);
    const p = placements.find((q) => q.tool_id === r.toolId);
    if (!p) return;
    const moved = Math.hypot(pt.x - r.startPt.x, pt.y - r.startPt.y) > 0.4;
    const raw = normaliseDegrees(r.base + (angleOf(pt, r.centre) - r.startAngle));
    // Shift snaps the turn to 15 degree steps; Ctrl lines it up with another tool's angle
    const deg = e.shiftKey
      ? Math.round(raw / 15) * 15
      : e.ctrlKey || e.metaKey
        ? snapAngleTo(
            raw,
            placements.filter((q) => q.tool_id !== p.tool_id).map((q) => q.rotation_deg),
          )
        : snapTurn(raw);
    rotating = { ...r, moved: r.moved || moved };
    rotPreview = moved
      ? held(clampPlacement({ ...p, rotation_deg: deg }, grid, tools.get(p.tool_id) ?? [], insetMm))
      : p;
  }

  function endRotate(e: PointerEvent, cancelled = false) {
    const r = rotating;
    if (!r) return;
    (e.currentTarget as Element).releasePointerCapture?.(e.pointerId);
    const preview = rotPreview;
    rotating = null;
    rotPreview = null;
    if (cancelled || !r.moved) return;
    const p = placements.find((q) => q.tool_id === r.toolId);
    if (!p || !preview || preview.rotation_deg === p.rotation_deg) return;
    lastTools = rememberMove(lastTools, p.tool_id, p);
    onplace(preview);
  }

  /** Wheel zoom, added non-passively so the page does not scroll under the cursor. */
  $effect(() => {
    const el = planeEl;
    if (!el) return;
    const onwheel = (event: WheelEvent) => {
      event.preventDefault();
      const pt = toMm(event);
      // 1.15 per notch, the trace editor's factor; exponential so out undoes in.
      const factor = Math.exp(-event.deltaY * 0.0016);
      const at = planeAnchor(zoom, box, pt);
      zoom = zoomAbout(zoom, factor, at.x, at.y, box.w, box.h, false);
    };
    el.addEventListener('wheel', onwheel, { passive: false });
    return () => el.removeEventListener('wheel', onwheel);
  });

  /** A press on the floor — not on a pocket, channel or handle — drags the view. */
  function startPan(e: PointerEvent) {
    if (e.button !== 0 || e.shiftKey || e.ctrlKey || e.metaKey) return;
    if ((e.target as Element | null)?.closest('[data-plane-role]')) return;
    e.preventDefault();
    const from = zoom;
    const pxPerMm = svg?.getScreenCTM()?.a;
    if (!pxPerMm) return;
    const target = e.currentTarget as Element;
    panning = true;
    target.setPointerCapture?.(e.pointerId);
    const move = (ev: PointerEvent) => {
      zoom = panPlane(from, ev.clientX - e.clientX, ev.clientY - e.clientY, pxPerMm);
    };
    const up = (ev: PointerEvent) => {
      panning = false;
      target.releasePointerCapture?.(ev.pointerId);
      svg?.removeEventListener('pointermove', move);
      svg?.removeEventListener('pointerup', up);
      svg?.removeEventListener('pointercancel', up);
    };
    svg?.addEventListener('pointermove', move);
    svg?.addEventListener('pointerup', up);
    svg?.addEventListener('pointercancel', up);
  }

  function zoomIn() {
    zoom = zoomTo(zoom, zoom.scale * ZOOM_STEP, box.w, box.h, false);
  }

  function zoomOut() {
    zoom = zoomTo(zoom, zoom.scale / ZOOM_STEP, box.w, box.h, false);
  }

  function resetZoom() {
    zoom = { ...IDENTITY };
  }

  function startLabelRotate(e: PointerEvent, index: number) {
    if (busy || e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
    const l = labels[index];
    const centre = { x: l.x_mm, y: l.y_mm };
    const pt = toMm(e);
    rotatingLabel = {
      index,
      centre,
      startPt: pt,
      startAngle: angleOf(pt, centre),
      base: l.rotation_deg,
      moved: false,
    };
    labelRotPreview = l;
  }

  /** A label turn: Shift snaps to 15 degree steps, Ctrl to another object's angle. */
  function moveLabelRotate(e: PointerEvent) {
    const r = rotatingLabel;
    if (!r) return;
    const pt = toMm(e);
    const l = labels[r.index];
    if (!l) return;
    const moved = Math.hypot(pt.x - r.startPt.x, pt.y - r.startPt.y) > 0.4;
    const raw = normaliseDegrees(r.base + (angleOf(pt, r.centre) - r.startAngle));
    const notable = [
      ...placements.map((q) => q.rotation_deg),
      ...labels.filter((_, i) => i !== r.index).map((q) => q.rotation_deg),
    ];
    const deg = e.shiftKey
      ? Math.round(raw / 15) * 15
      : e.ctrlKey || e.metaKey
        ? snapAngleTo(raw, notable)
        : snapTurn(raw);
    rotatingLabel = { ...r, moved: r.moved || moved };
    labelRotPreview = moved ? { ...l, rotation_deg: deg } : l;
  }

  function endLabelRotate(e: PointerEvent, cancelled = false) {
    const r = rotatingLabel;
    if (!r) return;
    (e.currentTarget as Element).releasePointerCapture?.(e.pointerId);
    const preview = labelRotPreview;
    rotatingLabel = null;
    labelRotPreview = null;
    if (cancelled || !preview) return;
    const l = labels[r.index];
    if (!l) return;
    if (preview.rotation_deg === l.rotation_deg) return;
    lastLabels = rememberMove(lastLabels, r.index, l);
    onlabel?.(labels.map((x, i) => (i === r.index ? preview : x)));
  }

  const shownLabels = $derived(
    view.labels.map((l, i) => {
      if (rotatingLabel && rotatingLabel.index === i && labelRotPreview) return labelRotPreview;
      return dragLabel?.index === i && labelPreview ? labelPreview : l;
    }),
  );

  function startLabelDrag(e: PointerEvent, index: number) {
    if (busy || gesture || e.button !== 0) return;
    e.preventDefault();
    (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
    const l = labels[index];
    dragLabel = { index, start: toMm(e), startLabel: l };
    labelPreview = l;
  }

  function moveLabelDrag(e: PointerEvent) {
    const d = dragLabel;
    if (!d) return;
    const pt = toMm(e);
    let x = d.startLabel.x_mm + (pt.x - d.start.x);
    let y = d.startLabel.y_mm + (pt.y - d.start.y);
    let guides: AlignLine[] = [];
    if (e.shiftKey) {
      const dx = x - d.startLabel.x_mm;
      const dy = y - d.startLabel.y_mm;
      if (Math.abs(dx) >= Math.abs(dy)) {
        y = d.startLabel.y_mm;
        guides = [{ axis: 'y', v: y }];
      } else {
        x = d.startLabel.x_mm;
        guides = [{ axis: 'x', v: x }];
      }
    }
    if (!e.altKey) {
      const near = alignSnap(alignLines([{ x, y }], []), alignTargets(new Set([`l${d.index}`])), reach);
      const snap = besideLock(guides, near);
      x += snap.dx;
      y += snap.dy;
      guides = snap.guides;
    }
    alignGuides = guides;
    labelPreview = { ...d.startLabel, x_mm: x, y_mm: y };
  }

  function endLabelDrag(e: PointerEvent) {
    const d = dragLabel;
    if (!d) return;
    (e.currentTarget as Element).releasePointerCapture?.(e.pointerId);
    const released = labelPreview;
    dragLabel = null;
    labelPreview = null;
    alignGuides = [];
    if (released && (released.x_mm !== d.startLabel.x_mm || released.y_mm !== d.startLabel.y_mm)) {
      lastLabels = rememberMove(lastLabels, d.index, d.startLabel);
      onlabel?.(labels.map((l, i) => (i === d.index ? released : l)));
    }
  }

  function moveDrag(e: PointerEvent) {
    const d = dragging;
    if (!d) return;
    const now = toMm(e);
    const dx = now.x - d.start.x;
    const dy = now.y - d.start.y;
    const candidate = dragPlacement(
      d.startPlacement,
      dx,
      dy,
      grid,
      tools.get(d.toolId) ?? [],
      insetMm,
    );
    // Shift locks the move to its dominant axis; it lines up with the others unless Alt is held
    let cand = candidate;
    let guides: AlignLine[] = [];
    if (e.shiftKey) {
      const mx = cand.x_mm - d.startPlacement.x_mm;
      const my = cand.y_mm - d.startPlacement.y_mm;
      // the locked axis shows as a guide through the tool's fixed coordinate
      if (Math.abs(mx) >= Math.abs(my)) {
        cand = { ...cand, y_mm: d.startPlacement.y_mm };
        guides = [{ axis: 'y', v: d.startPlacement.y_mm }];
      } else {
        cand = { ...cand, x_mm: d.startPlacement.x_mm };
        guides = [{ axis: 'x', v: d.startPlacement.x_mm }];
      }
    }
    if (!e.altKey) {
      const ring0 = pocketRings.get(d.toolId);
      const ring = ring0 && ring0.ring.length >= 3 ? ringAt(ring0.ring, ring0.at, cand) : [];
      const near = alignSnap(
        alignLines(ring, handles(cand.tool_id, cand)),
        alignTargets(new Set([`t${d.toolId}`])),
        reach,
      );
      const snap = besideLock(guides, near);
      if (snap.dx !== 0 || snap.dy !== 0) {
        cand = { ...cand, x_mm: cand.x_mm + snap.dx, y_mm: cand.y_mm + snap.dy };
      }
      guides = snap.guides;
    }
    alignGuides = guides;
    cand = held(cand);
    // the tool margin: a dragged tool stops at another tool's band
    const mine = pocketRings.get(d.toolId);
    if (collide && mine && mine.margin.length >= 3) {
      const halo = ringAt(mine.margin, mine.at, cand);
      const blocked = items.some(
        (it) =>
          it.p.tool_id !== d.toolId && it.margin.length >= 3 && ringsOverlap(halo, it.margin),
      );
      if (blocked) return;
    }
    dragPreview = cand;
  }

  function endDrag(e: PointerEvent) {
    const d = dragging;
    if (!d) return;
    (e.currentTarget as Element).releasePointerCapture?.(e.pointerId);
    const released = dragPreview;
    const lined = alignGuides;
    dragging = null;
    alignGuides = [];
    dragPreview = null;
    if (!released) return;
    // snap at the drop, then clamp: the clamp has the last word at the wall
    // an axis that lined up with another object keeps that over the grid step
    const to = onGrid(bandAt(released));
    const stepped = { ...released, x_mm: released.x_mm + to.dx, y_mm: released.y_mm + to.dy };
    for (const { axis } of lined) stepped[`${axis}_mm`] = released[`${axis}_mm`];
    const final = held(clampPlacement(stepped, grid, tools.get(d.toolId) ?? [], insetMm));
    // the clamp rounds to 0.01 mm: a plain click must not count as a move and rebuild
    const s = d.startPlacement;
    if (Math.abs(final.x_mm - s.x_mm) > 0.01 || Math.abs(final.y_mm - s.y_mm) > 0.01) {
      lastTools = rememberMove(lastTools, d.toolId, d.startPlacement);
      onplace(final);
    }
  }

  function openAddMenu(e: MouseEvent) {
    e.preventDefault();
    const at = toMm(e);
    if (!busy && at.x >= 0 && at.x <= width && at.y >= 0 && at.y <= height) {
      // a right click on an unpicked item picks it first
      const key = (e.target as Element).closest('[data-key]')?.getAttribute('data-key');
      if (key) pickedHole = '';
      if (key && !selected.has(key)) selected = withGroups(board, [key]);
      // a tool's own finger hole is not a selectable item: offer its removal by name
      const id = (e.target as Element).getAttribute('data-hole');
      const hole = shownHoles.find((h) => !h.onBin && h.key === id);
      onaddmenu(at, e, {
        ...describe(board, selected),
        moved: [...selected].some(resettable),
        dropHole: hole && (() => changeHole(hole.target)),
      });
    }
  }

  export function addFingerHole(at: Point, shape: HoleShape) {
    if (busy) return;
    const cut = fingerHoleAt(at, shape);
    const owner = pocketAtPoint(at, items);
    if (owner) {
      const id = owner.p.tool_id;
      onholes?.(id, [...(holes.get(id) ?? []), cutInToolFrame(cut, owner.frame)]);
    } else {
      onchannel?.([...channels, snapAndClampChannel(cut, grid, insetMm, 0)]);
    }
  }

  function holeKey({ toolId, index }: HoleTarget): string {
    return toolId === null ? String(index) : `${toolId}-${index}`;
  }

  function drawnHole(target: HoleTarget, cut: Cut) {
    const key = holeKey(target);
    const held = dragChannel && holeKey(dragChannel.target) === key && channelPreview
      ? channelPreview
      : cut;
    return {
      target,
      onBin: target.toolId === null,
      key,
      cut: held,
      half: channelHalfExtent(held),
      ring: clipToInterior(cutFootprint(held), inner),
    };
  }

  const shownHoles = $derived([
    ...items.flatMap(({ p, frame }) => (holes.get(p.tool_id) ?? []).map((cut, index) =>
      drawnHole({ toolId: p.tool_id, index }, cutOnPlane(cut, frame)),
    )),
    ...view.channels.map((cut, index) => drawnHole({ toolId: null, index }, cut)),
  ]);

  function changeHole({ toolId, index }: HoleTarget, next?: Cut) {
    // the holes after a removed one move up: the pick would land on a neighbour
    if (!next) pickedHole = '';
    if (toolId === null) {
      onchannel?.(next
        ? channels.map((c, i) => (i === index ? next : c))
        : channels.filter((_, i) => i !== index));
      return;
    }
    const owner = items.find(({ p }) => p.tool_id === toolId);
    if (!owner) return;
    const stored = holes.get(toolId) ?? [];
    const local = next && cutInToolFrame(next, owner.frame);
    onholes?.(toolId, local
      ? stored.map((c, i) => (i === index ? local : c))
      : stored.filter((_, i) => i !== index));
  }

  function startHoleDrag(e: PointerEvent, target: HoleTarget, cut: Cut, turn = false) {
    if (busy || gesture || e.button !== 0) return;
    e.preventDefault();
    (e.currentTarget as SVGElement).focus?.();
    (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
    dragChannel = { target, start: toMm(e), startCut: cut, turn, moved: false };
    channelPreview = cut;
  }

  function positionHole(target: HoleTarget, cut: Cut, step: number): Cut {
    // steps are counted from where the drawn grid starts
    const [x, y] = [vLines[0], hLines[0]];
    const at = snapCutCentre({ ...cut, x: cut.x - x, y: cut.y - y }, step);
    const stepped = { ...cut, x: at.x + x, y: at.y + y };
    return target.toolId === null ? snapAndClampChannel(stepped, grid, insetMm, 0) : stepped;
  }

  function moveHoleDrag(e: PointerEvent) {
    const d = dragChannel;
    if (!d) return;
    const now = toMm(e);
    const c = d.startCut;
    const dx = now.x - d.start.x;
    const dy = now.y - d.start.y;
    d.moved ||= d.turn ? Math.hypot(dx, dy) > 0.4 : dx !== 0 || dy !== 0;
    if (!d.moved) return;
    let moved = { ...c, x: c.x + dx, y: c.y + dy };
    if (d.turn) {
      const raw = normaliseDegrees((c.rotation ?? 0) + angleOf(now, c) - angleOf(d.start, c));
      moved = { ...c, rotation: e.shiftKey ? Math.round(raw * 100) / 100 : snapTurn(raw) };
    } else if (d.target.toolId === null && !e.altKey) {
      const skip = new Set([`c${d.target.index}`]);
      const snap = alignSnap(alignLines(cutFootprint(moved)), alignTargets(skip), reach);
      moved = { ...moved, x: moved.x + snap.dx, y: moved.y + snap.dy };
      alignGuides = snap.guides;
    }
    channelPreview = positionHole(d.target, moved, 0);
  }

  function visibleHole(cut: Cut): boolean {
    return clipToInterior(cutFootprint(cut), inner).length >= 3;
  }

  function endHoleDrag(e: PointerEvent) {
    const d = dragChannel;
    if (!d) return;
    (e.currentTarget as Element).releasePointerCapture?.(e.pointerId);
    const released = channelPreview;
    const lined = alignGuides.length > 0;
    alignGuides = [];
    dragChannel = null;
    channelPreview = null;
    if (busy || !released || e.type === 'pointercancel' || !d.moved) return;
    const final = positionHole(d.target, released, d.turn || lined ? 0 : snapStep);
    const { x, y, rotation } = d.startCut;
    if (final.x === x && final.y === y && final.rotation === rotation) return;
    if (d.target.toolId === null) {
      lastChannels = rememberMove(lastChannels, d.target.index, d.startCut);
    } else if (!visibleHole(final)) {
      return;
    }
    changeHole(d.target, final);
  }

  function nudgeHoleKey(e: KeyboardEvent, target: HoleTarget, cut: Cut) {
    if (busy || (target.toolId === null && nudgeSelected(e, `c${target.index}`))) return;
    const onBin = target.toolId === null;
    const next = nudgeChannel(cut, e.key, e.shiftKey, grid, insetMm, onBin);
    if (next === cut) return;
    e.preventDefault();
    if (next.x === cut.x && next.y === cut.y) return;
    if (onBin) {
      const i = target.index;
      lastChannels = rememberNudge(lastChannels, i, cut, sinceNudge(`c${i}`));
    } else if (!visibleHole(next)) {
      return;
    }
    changeHole(target, next);
  }

  /** Arrows nudge the focused placed tool: 0.5 mm, 2 mm with Shift, clamped to the keep-out. */
  function nudgeKey(e: KeyboardEvent, placement: Placement) {
    if (busy || nudgeSelected(e, `t${placement.tool_id}`)) return;
    const next = nudgePlacement(
      placement,
      e.key,
      e.shiftKey,
      grid,
      tools.get(placement.tool_id) ?? [],
      insetMm,
    );
    if (next === placement) return;
    e.preventDefault();
    lastTools = rememberNudge(
      lastTools,
      placement.tool_id,
      placement,
      sinceNudge(`t${placement.tool_id}`),
    );
    (onnudge ?? onplace)(held(next));
  }

  /** Milliseconds since this element was last nudged, or null when it was not nudged. */
  function sinceNudge(key: string): number | null {
    const at = nudgedAt[key];
    nudgedAt[key] = Date.now();
    return at === undefined ? null : Date.now() - at;
  }

  // A refit moves the tools as one: remembered places move with them.
  let seen: { grid: Grid; placements: Placement[] } | null = null;
  $effect.pre(() => {
    const now = { grid, placements };
    const was = seen;
    seen = now;
    if (!was || (was.grid.x === now.grid.x && was.grid.y === now.grid.y)) return;
    const moves = now.placements.flatMap((p) => {
      const o = was.placements.find((q) => q.tool_id === p.tool_id);
      return o ? [{ x: p.x_mm - o.x_mm, y: p.y_mm - o.y_mm }] : [];
    });
    const middle = (v: number[]) => v.sort((a, b) => a - b)[v.length >> 1] ?? 0;
    const dx = middle(moves.map((m) => m.x));
    const dy = middle(moves.map((m) => m.y));
    untrack(() => {
      lastTools = Object.fromEntries(
        Object.entries(lastTools).map(([id, p]) => [id, { ...p, x_mm: p.x_mm + dx, y_mm: p.y_mm + dy }]),
      );
    });
  });

  // An element that left the board has nothing to go back to.
  let previousToolCount = 0;
  $effect.pre(() => {
    const ids = placements.map((p) => p.tool_id);
    untrack(() => (lastTools = ids.length < previousToolCount ? {} : prune(lastTools, ids)));
    previousToolCount = ids.length;
  });

  let previousLabelCount = 0;
  $effect.pre(() => {
    const count = labels.length;
    if (count < previousLabelCount) lastLabels = {};
    previousLabelCount = count;
  });

  /** Note where the items a change is about to move were. */
  function remember(next: PlaneItems) {
    next.placements.forEach((p, i) => {
      const was = placements[i];
      if (p !== was) lastTools = rememberMove(lastTools, was.tool_id, was);
    });
    next.channels.forEach((c, i) => {
      if (c !== channels[i]) lastChannels = rememberMove(lastChannels, i, channels[i]);
    });
    next.labels.forEach((l, i) => {
      if (l !== labels[i]) lastLabels = rememberMove(lastLabels, i, labels[i]);
    });
  }

  function resettable(key: string): boolean {
    const i = Number(key.slice(1));
    const memory = key[0] === 't' ? lastTools : key[0] === 'c' ? lastChannels : lastLabels;
    return memory[i] !== undefined;
  }

  /** The room a tool takes at a pose: its margin band, or its pocket until that is known. */
  function bandAt(p: Placement): Point[] {
    const r = pocketRings.get(p.tool_id);
    if (!r) return placedPoints(tools.get(p.tool_id) ?? [], p);
    return ringAt(r.margin.length >= 3 ? r.margin : r.ring, r.at, p);
  }

  /** `to` inside the walls, or the nearest pose to it that is clear of `others`, if any is. */
  function freeSpot(to: Placement, others: Point[][]): Placement | null {
    for (let r = 0; r <= Math.max(width, height); r += 3) {
      for (let a = 0; a < (r ? 16 : 1); a++) {
        const turn = (a * Math.PI) / 8;
        const at = held({ ...to, x_mm: to.x_mm + r * Math.cos(turn), y_mm: to.y_mm + r * Math.sin(turn) });
        const band = bandAt(at);
        if (!others.some((o) => ringsOverlap(band, o))) return at;
      }
    }
    return null;
  }

  /** Put the picked items back where they were before their last move. The rest stay put: a
   *  tool whose old spot has been taken since goes to the nearest clear one. Groups and pins
   *  stay. */
  function resetPicked() {
    const going = (p: Placement) => (selected.has(`t${p.tool_id}`) ? lastTools[p.tool_id] : undefined);
    const taken = placements.filter((p) => !going(p)).map(bandAt);
    // a turn or size going back needs a refit, as making it did
    let refit = false;
    const next = {
      placements: placements.map((p) => {
        const was = going(p);
        if (!was) return p;
        lastTools = forget(lastTools, p.tool_id);
        const to = { ...was, group: p.group };
        const spot = collide ? freeSpot(to, taken) : held(to);
        refit ||= !spot || was.rotation_deg !== p.rotation_deg || was.scale !== p.scale;
        taken.push(bandAt(spot ?? to));
        return spot ?? to;
      }),
      channels: channels.map((c, i) => {
        // a channel pinned to a picked tool goes back with it
        const picked = selected.has(`c${i}`) || selected.has(`t${c.pinned_to}`);
        const was = picked && lastChannels[i];
        if (!was) return c;
        lastChannels = forget(lastChannels, i);
        return { ...was, group: c.group, pinned_to: c.pinned_to };
      }),
      labels: labels.map((l, i) => {
        const was = selected.has(`l${i}`) && lastLabels[i];
        if (!was) return l;
        lastLabels = forget(lastLabels, i);
        return { ...was, group: l.group };
      }),
    };
    const same = <T,>(a: T[], b: T[]) => a.every((x, i) => x === b[i]);
    if (
      same(next.placements, placements) &&
      same(next.channels, channels) &&
      same(next.labels, labels)
    ) {
      return;
    }
    onitems?.(next, refit);
  }

  // Removing a channel shifts the indices of the ones that follow it.
  $effect.pre(() => {
    const count = channels.length;
    if (count < previousChannelCount) lastChannels = {};
    previousChannelCount = count;
  });

  /** The drawn points of one item: what the selection box and the walls measure. */
  function pointsOf(key: string): Point[] {
    const i = Number(key.slice(1));
    if (key[0] === 't') return items.find((it) => it.p.tool_id === i)?.pts ?? [];
    if (key[0] === 'c') return view.channels[i] ? cutFootprint(view.channels[i]) : [];
    const l = shownLabels[i];
    if (!l) return [];
    // a label's box is estimated from its size and length
    const w = l.size_mm * 0.3 * l.text.length;
    const h = l.size_mm / 2;
    const box = [{ x: -w, y: -h }, { x: w, y: -h }, { x: w, y: h }, { x: -w, y: h }];
    return placedPoints(box, { tool_id: 0, x_mm: l.x_mm, y_mm: l.y_mm, rotation_deg: l.rotation_deg });
  }

  /** What the walls measure: a tool's margin band, else the item as drawn. */
  function wallsOf(key: string): Point[] {
    const band = items.find((it) => `t${it.p.tool_id}` === key)?.margin ?? [];
    return band.length >= 3 ? band : pointsOf(key);
  }

  /** The selection's handles keep their size on screen as the bin grows. */
  const knob = $derived(Math.max(1.4, box.w / 180) / zoom.scale);

  /** How near a line or size has to be to snap onto it: gentle, about 1 mm on a small bin and
   *  a few pixels at any size or zoom. */
  const reach = $derived(0.75 * knob);

  /** How far a lone pick is turned: its box and handles turn with it. */
  function turnOf(key: string): number {
    const i = Number(key.slice(1));
    if (key[0] === 't') return items.find((it) => it.p.tool_id === i)?.p.rotation_deg ?? 0;
    return (key[0] === 'c' ? view.channels[i]?.rotation : shownLabels[i]?.rotation_deg) ?? 0;
  }

  /** The box round the pick (upright round several), with where its handles sit. */
  const selBox = $derived.by(() => {
    const pts = [...selected].flatMap(pointsOf);
    if (!pts.length) return null;
    const deg = selected.size === 1 ? turnOf([...selected][0]) : 0;
    const zero = { x: 0, y: 0 };
    const b = bounds(pts.map((p) => transformPoint(p, zero, { deg: -deg })));
    const at = (x: number, y: number) => transformPoint({ x, y }, zero, { deg });
    return {
      deg,
      corners: [at(b.minX, b.minY), at(b.maxX, b.minY), at(b.maxX, b.maxY), at(b.minX, b.maxY)],
      turn: at((b.minX + b.maxX) / 2, b.minY - 3 * knob),
      size: at(b.maxX, b.maxY),
      under: at((b.minX + b.maxX) / 2, b.maxY + 3 * knob),
      beside: at(b.minX - 3 * knob, (b.minY + b.maxY) / 2),
    };
  });

  /** A lone tool's own width and height at its current size, clearance left out, each written
   *  along the side of the box it measures. */
  const measures = $derived.by(() => {
    const p = selected.size === 1 ? view.placements.find((q) => selected.has(`t${q.tool_id}`)) : null;
    if (!p || !selBox) return [];
    const { width: w, height: h } = outlineBox(tools.get(p.tool_id) ?? []);
    const mm = (v: number) => `${(v * (p.scale ?? 1)).toFixed(1)} mm`;
    // never upside down
    const level = (deg: number) => ((((deg + 90) % 180) + 180) % 180) - 90;
    return [
      { id: 'width', at: selBox.under, deg: level(selBox.deg), text: mm(w) },
      { id: 'height', at: selBox.beside, deg: level(selBox.deg - 90), text: mm(h) },
    ];
  });

  export function select(action: SelectAction) {
    const hole = shownHoles.find((h) => !h.onBin && h.key === pickedHole);
    if (action === 'all' || action === 'none') pickedHole = '';
    if (action === 'all') selected = allKeys(board);
    else if (action === 'none') selected = new Set();
    else if (action === 'remove' && hole && !busy) changeHole(hole.target);
    else if (busy || selected.size < (action === 'group' ? 2 : 1)) return;
    else if (action === 'reset') resetPicked();
    else if (action === 'size') {
      const next = originalSize(board, selected);
      remember(next);
      onitems?.(next, false);
    }
    else if (action === 'remove') {
      const next = removeItems(board, selected);
      onitems?.(next, next.placements.length < placements.length);
    } else onitems?.(regroup(board, selected, action === 'group'), false);
  }

  /** Change the pick at once, kept inside the walls. */
  function apply(change: Transform) {
    const centre = outlineCentre([...selected].flatMap(pointsOf));
    const walls = [...selected].flatMap(wallsOf);
    const wall = shiftInside(bounds(walls.map((p) => transformPoint(p, centre, change))), inner);
    const kept = { ...change, dx: (change.dx ?? 0) + wall.dx, dy: (change.dy ?? 0) + wall.dy };
    const next = transformItems(board, selected, centre, kept, tools);
    // one memory for a burst of nudges
    const since = sinceNudge('pick');
    if (since === null || since > 800) remember(next);
    onitems?.(next, !wall.fits);
  }

  function startGesture(e: PointerEvent, kind: 'move' | 'turn' | 'size') {
    if (busy || e.button !== 0) return;
    e.preventDefault();
    (e.target as SVGElement).focus?.();
    svg?.setPointerCapture?.(e.pointerId);
    const points = [...selected].flatMap(pointsOf);
    change = {};
    gesture = { kind, start: toMm(e), centre: outlineCentre(points), points, pad: padOf(points), walls: [...selected].flatMap(wallsOf) };
  }

  /** Captured ahead of the elements' own drags: it picks, and takes over for several items. */
  function pressPlane(e: PointerEvent) {
    if (e.button !== 0) return;
    const el = e.target as Element;
    const handle = el.closest('.rotate-handle, .size-handle');
    const key = handle ? null : (el.closest('[data-key]')?.getAttribute('data-key') ?? null);
    const floor = !el.closest('[data-plane-role]');
    const picked = key !== null && selected.has(key);
    if (!handle) pickedHole = el.closest('[data-hole]')?.getAttribute('data-hole') ?? '';
    if (pickedHole) selected = new Set();
    const add = e.shiftKey || e.ctrlKey || e.metaKey;
    press = { x: e.clientX, y: e.clientY, key, floor, add, drop: add && picked };
    if (key !== null) {
      if (!picked) selected = add ? toggleKey(board, selected, key) : withGroups(board, [key]);
      // the tool under the press becomes the one the drawer shows
      if (key[0] === 't' && !press.drop) onpick?.(Number(key.slice(1)));
      if (selected.size > 1) startGesture(e, 'move');
    } else if (floor && add) {
      svg?.setPointerCapture?.(e.pointerId);
      marquee = { from: toMm(e), to: toMm(e) };
    }
  }

  type Gesture = NonNullable<typeof gesture>;

  /** The shift that keeps the gesture's items inside the walls after `next`. */
  function inside(g: Gesture, next: Transform) {
    return shiftInside(bounds(g.walls.map((p) => transformPoint(p, g.centre, next))), inner);
  }

  /** Whether a picked tool's margin band would enter an unpicked one's. */
  function blocked(g: Gesture, next: Transform): boolean {
    if (!collide) return false;
    return transformItems(board, selected, g.centre, next, tools).placements.some((p) => {
      const r = pocketRings.get(p.tool_id);
      if (!selected.has(`t${p.tool_id}`) || !r || r.margin.length < 3) return false;
      const halo = ringAt(r.margin, r.at, p);
      return items.some(
        (it) => !selected.has(`t${it.p.tool_id}`) && it.margin.length >= 3 && ringsOverlap(halo, it.margin),
      );
    });
  }

  /** How much of a lone tool's pocket is clearance, which a resize leaves as it is. */
  function padOf(points: Point[]): Point {
    const p = selected.size === 1 ? placements.find((q) => selected.has(`t${q.tool_id}`)) : null;
    const outline = p ? (tools.get(p.tool_id) ?? []) : [];
    if (!p || !outline.length) return { x: 0, y: 0 };
    const [ring, bare] = [bounds(points), bounds(placedPoints(outline, p))];
    return {
      x: ring.maxX - ring.minX - (bare.maxX - bare.minX),
      y: ring.maxY - ring.minY - (bare.maxY - bare.minY),
    };
  }

  /** A resize factor nudged so the pick's width or height equals another item's, with a guide
   *  along both pairs of edges. */
  function matchSize(g: Gesture, scale: number): { scale: number; guides: AlignLine[] } {
    const mine = bounds(g.points);
    let best = { off: reach, scale, guides: [] as AlignLine[] };
    for (const key of allKeys(board)) {
      if (!align || selected.has(key)) continue;
      const other = bounds(pointsOf(key));
      for (const [axis, lo, hi] of [['x', 'minX', 'maxX'], ['y', 'minY', 'maxY']] as const) {
        const own = mine[hi] - mine[lo];
        const want = other[hi] - other[lo];
        const off = Math.abs(own * scale - want);
        const bare = own - g.pad[axis];
        if (bare <= 0 || off > best.off) continue;
        const half = want / 2;
        const lines = [other[lo], other[hi], g.centre[axis] - half, g.centre[axis] + half];
        best = { off, scale: (want - g.pad[axis]) / bare, guides: lines.map((v) => ({ axis, v })) };
      }
    }
    return best;
  }

  function movePlane(e: PointerEvent) {
    if (marquee) marquee = { ...marquee, to: toMm(e) };
    const g = gesture;
    // within a few pixels it is still a click
    if (!g || (press && Math.hypot(e.clientX - press.x, e.clientY - press.y) <= 3)) return;
    const now = toMm(e);
    let next: Transform;
    let guides: AlignLine[] = [];
    if (g.kind === 'move') {
      let dx = now.x - g.start.x;
      let dy = now.y - g.start.y;
      if (e.shiftKey) Math.abs(dx) >= Math.abs(dy) ? (dy = 0) : (dx = 0);
      const lockX = e.shiftKey && dx === 0;
      const lockY = e.shiftKey && dy === 0;
      const to = onGrid(g.walls.map((p) => ({ x: p.x + dx, y: p.y + dy })));
      if (!lockX) dx += to.dx;
      if (!lockY) dy += to.dy;
      if (!e.altKey) {
        const moved = alignLines(g.points.map((p) => ({ x: p.x + dx, y: p.y + dy })));
        const snap = alignSnap(moved, alignTargets(selected), reach);
        if (!lockX) dx += snap.dx;
        if (!lockY) dy += snap.dy;
        guides = snap.guides.filter((l) => !(l.axis === 'x' ? lockX : lockY));
      }
      next = { dx, dy };
    } else if (g.kind === 'turn') {
      const raw = normaliseDegrees(angleOf(now, g.centre) - angleOf(g.start, g.centre));
      next = { deg: e.shiftKey ? Math.round(raw / 15) * 15 : snapTurn(raw) };
    } else {
      const from = (p: Point) => Math.hypot(p.x - g.centre.x, p.y - g.centre.y);
      let scale = from(now) / (from(g.start) || 1);
      if (!e.altKey) ({ scale, guides } = matchSize(g, scale));
      next = { scale: limitScale(board, selected, scale) };
      if (next.scale !== scale) guides = [];
    }
    const wall = inside(g, next);
    next = { ...next, dx: (next.dx ?? 0) + wall.dx, dy: (next.dy ?? 0) + wall.dy };
    // only a move stops at a neighbour's band: after a turn or resize the API moves them apart
    if (g.kind === 'move' && blocked(g, next)) return;
    change = next;
    // a wall that pushed the pick back has taken it off its line
    alignGuides = guides.filter((l) => !(l.axis === 'x' ? wall.dx : wall.dy));
  }

  function releasePlane(e: PointerEvent) {
    const clicked =
      press && e.type !== 'pointercancel' && Math.hypot(e.clientX - press.x, e.clientY - press.y) <= 3
        ? press
        : null;
    press = null;
    if (gesture) {
      const { dx, dy, deg, scale = 1 } = change;
      const changed = Boolean(dx || dy || deg || scale !== 1);
      const next = view;
      const fits = inside(gesture, change).fits;
      gesture = null;
      if (changed && e.type !== 'pointercancel') {
        remember(next);
        onitems?.(next, !fits);
      }
    }
    alignGuides = [];
    if (marquee && !clicked) {
      const area = bounds([marquee.from, marquee.to]);
      const hit = [...allKeys(board)].filter((key) => {
        const b = bounds(pointsOf(key));
        return b.minX <= area.maxX && b.maxX >= area.minX && b.minY <= area.maxY && b.maxY >= area.minY;
      });
      selected = withGroups(board, [...selected, ...hit]);
    }
    marquee = null;
    if (!clicked) return;
    if (clicked.key !== null) {
      if (clicked.drop) selected = toggleKey(board, selected, clicked.key);
      else if (!clicked.add) selected = withGroups(board, [clicked.key]);
    } else if (clicked.floor && !clicked.add) {
      selected = new Set();
    }
  }

  /** Arrows move several picked items together; false leaves the key to the one in focus. */
  function nudgeSelected(e: KeyboardEvent, key: string): boolean {
    const dir = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
    if (!dir || selected.size < 2 || !selected.has(key)) return false;
    e.preventDefault();
    const step = e.shiftKey ? 2 : 0.5;
    apply({ dx: dir[0] * step, dy: dir[1] * step });
    return true;
  }
</script>

<div
  class="plane"
  data-testid="layout-plane"
  bind:this={planeEl}
  bind:clientWidth={planeW}
  bind:clientHeight={planeH}
>
  <div class="zoom" data-testid="plane-zoom">
    <button
      type="button"
      onclick={zoomOut}
      disabled={zoom.scale <= MIN_ZOOM}
      title="Zoom out"
      data-testid="zoom-out">−</button
    >
    <span class="zoom-level" data-testid="zoom-level">{zoomPercent}%</span>
    <button
      type="button"
      onclick={zoomIn}
      disabled={zoom.scale >= MAX_ZOOM}
      title="Zoom in"
      data-testid="zoom-in">+</button
    >
    <button
      type="button"
      onclick={resetZoom}
      disabled={zoom.scale === 1 && zoom.tx === 0 && zoom.ty === 0}
      title="Fit"
      data-testid="zoom-reset">Fit</button
    >
  </div>
  <svg
    bind:this={svg}
    {viewBox}
    preserveAspectRatio="xMidYMid meet"
    role="application"
    aria-label="Bin layout"
    data-testid="layout-svg"
    style="cursor: {cursor}"
    oncontextmenu={openAddMenu}
    onpointerdowncapture={pressPlane}
    onpointerdown={startPan}
    onpointermove={(e) => {
      hoverAt(e);
      movePlane(e);
    }}
    onpointerup={releasePlane}
    onpointercancel={releasePlane}
    onpointerleave={() => (hover = null)}
  >
    <!-- the bin floor -->
    <rect x="0" y="0" width={width} height={height} class="floor" />
    <!-- the grid at its pitch -->
    {#each vLines as x (x)}
      <line x1={x} y1={hLines[0]} x2={x} y2={hLines.at(-1)} class="grid-line" />
    {/each}
    {#each hLines as y (y)}
      <line x1={vLines[0]} y1={y} x2={vLines.at(-1)} y2={y} class="grid-line" />
    {/each}
    <!-- the interior keep-out the API's inset leaves: a pocket must stay inside it -->
    <rect
      x={inner.minX}
      y={inner.minY}
      width={Math.max(inner.maxX - inner.minX, 0)}
      height={Math.max(inner.maxY - inner.minY, 0)}
      class="keepout"
      data-testid="keepout"
    />

    {#each items as it (it.p.tool_id)}
      <g class="placed" data-testid={`placed-${it.p.tool_id}`}>
        {#if it.margin.length >= 3}
          <!-- the tool's margin band: no other tool or channel may enter it -->
          <path d={ringPath(it.margin)} class="margin-halo" data-testid={`margin-${it.p.tool_id}`} />
        {/if}
        {#if it.clip.length >= 3}
          <path
            d={ringPath(it.clip)}
            data-key={`t${it.p.tool_id}`}
            class={`pocket${selected.has(`t${it.p.tool_id}`) ? ' selected' : ''}${
              dragging?.toolId === it.p.tool_id ? ' dragging' : ''
            }`}
            role="button"
            tabindex="0"
            aria-label={`Move the placed tool at ${it.p.x_mm.toFixed(1)}, ${it.p.y_mm.toFixed(1)} mm`}
            aria-keyshortcuts="ArrowLeft ArrowRight ArrowUp ArrowDown"
            data-plane-role="pocket"
            data-testid={`pocket-${it.p.tool_id}`}
            onpointerdown={(e) => startDrag(e, it.p)}
            onpointermove={moveDrag}
            onpointerup={endDrag}
            onpointercancel={endDrag}
            onkeydown={(e) => nudgeKey(e, it.p)}
          />
        {/if}
        {#if selected.size === 1 && selected.has(`t${it.p.tool_id}`)}
        <!-- the turn handle, above the tool: drag to any angle (it snaps near a quarter turn) -->
        <g
          transform={`translate(${selBox?.turn.x} ${selBox?.turn.y}) scale(${knob})`}
          class="rotate-handle"
          role="button"
          tabindex="0"
          aria-label="Turn the placed tool: drag to any angle"
          data-plane-role="rotate"
          data-testid={`rotate-${it.p.tool_id}`}
          onpointerdown={(e) => startRotate(e, it.p)}
          onpointermove={moveRotate}
          onpointerup={(e) => endRotate(e)}
          onpointercancel={(e) => endRotate(e, true)}
        >
          <circle r="2.8" class="rot-bg" />
          <path d="M -0.9 1.9 A 2.1 2.1 0 1 1 1.9 -0.9" class="rot-arrow" />
        </g>
        {/if}
        {#if rotating && rotating.toolId === it.p.tool_id}
          <text
            class="rot-readout"
            transform={`translate(${selBox?.turn.x} ${selBox?.turn.y}) scale(${knob})`}
            y={-5}
            text-anchor="middle"
            data-testid={`turn-readout-${it.p.tool_id}`}
          >
            {Math.round(it.p.rotation_deg)}°
          </text>
        {/if}
      </g>
    {/each}

    {#each shownHoles as { target, onBin, key, cut: ch, half, ring } (key)}
      <!-- Keep the path mounted while the pointer has it, even outside the interior. -->
      <g class="channel" data-testid={onBin ? 'channel-' + key : undefined}>
        <path
          d={ring.length >= 3 ? ringPath(ring) : ''}
          class={{
            'channel-rect': true,
            selected: onBin ? selected.has(`c${target.index}`) : pickedHole === key,
            dragging: dragChannel !== null && holeKey(dragChannel.target) === key,
          }}
          role="button"
          tabindex={ring.length >= 3 ? 0 : -1}
          aria-label={`Move the notch at ${ch.x.toFixed(1)}, ${ch.y.toFixed(1)} mm`}
          aria-keyshortcuts="ArrowLeft ArrowRight ArrowUp ArrowDown"
          data-plane-role="channel"
          data-key={onBin ? `c${target.index}` : undefined}
          data-testid={onBin ? undefined : 'hole-' + key}
          data-hole={onBin ? undefined : key}
          onpointerdown={(e) => startHoleDrag(e, target, ch)}
          onpointermove={moveHoleDrag}
          onpointerup={endHoleDrag}
          onpointercancel={endHoleDrag}
          onkeydown={(e) => nudgeHoleKey(e, target, ch)}
        />
      </g>
      {@const picked = onBin ? selected.has(`c${target.index}`) : pickedHole === key}
      <!-- the turn handle, above the hole: drag to any angle (it snaps near a quarter turn) -->
      {#if picked && !(onBin && selected.size > 1) && (ring.length >= 3 || (dragChannel && holeKey(dragChannel.target) === key))}
        <g
          transform={onBin && selBox
            ? `translate(${selBox.turn.x} ${selBox.turn.y}) scale(${knob})`
            : `translate(${ch.x} ${ch.y - half.y - 3 * knob}) scale(${knob})`}
          class="rotate-handle"
          role="button"
          tabindex="0"
          aria-label="Turn the notch: drag to any angle"
          data-plane-role="rotate"
          data-testid={`${onBin ? 'channel' : 'hole'}-rotate-${key}`}
          onpointerdown={(e) => startHoleDrag(e, target, ch, true)}
          onpointermove={moveHoleDrag}
          onpointerup={endHoleDrag}
          onpointercancel={endHoleDrag}
        >
          <circle r="2.8" class="rot-bg" />
          <path d="M -0.9 1.9 A 2.1 2.1 0 1 1 1.9 -0.9" class="rot-arrow" />
        </g>
      {/if}
    {/each}

    {#each shownLabels as cur, i (i)}
      <g
        class={{ 'bin-label': true, selected: selected.has(`l${i}`) }}
        data-plane-role="label"
        data-key={`l${i}`}
        role="button"
        tabindex="-1"
        data-testid={`label-${i}`}
        transform={`rotate(${cur.rotation_deg} ${cur.x_mm} ${cur.y_mm})`}
        onpointerdown={(e) => startLabelDrag(e, i)}
        onpointermove={moveLabelDrag}
        onpointerup={endLabelDrag}
        onpointercancel={endLabelDrag}
      >
        <text
          x={cur.x_mm}
          y={cur.y_mm}
          text-anchor="middle"
          dominant-baseline="central"
          font-size={cur.size_mm}
          font-weight="700"
          font-family={cur.family === 'serif' ? 'Georgia, serif' : 'Arial, sans-serif'}
          class="bin-label-text"
        >{cur.text}</text>
        {#if selected.size === 1 && selected.has(`l${i}`)}
        <g
          class="rotate-handle label-rotate"
          role="button"
          tabindex="0"
          aria-label="Turn the label"
          data-testid={`label-rotate-${i}`}
          transform={`translate(${selBox?.turn.x} ${selBox?.turn.y}) scale(${knob})`}
          onpointerdown={(e) => startLabelRotate(e, i)}
          onpointermove={moveLabelRotate}
          onpointerup={(e) => endLabelRotate(e)}
          onpointercancel={(e) => endLabelRotate(e, true)}
        >
          <circle r="2.8" class="rot-bg" />
          <path d="M -0.9 1.9 A 2.1 2.1 0 1 1 1.9 -0.9" class="rot-arrow" />
        </g>
        {/if}
      </g>
    {/each}

    {#if selBox}
      <path class="selection-box" d={ringPath(selBox.corners)} data-testid="selection-box" />
      {#each measures as m (m.id)}
        <text
          class="rot-readout"
          transform={`translate(${m.at.x} ${m.at.y}) rotate(${m.deg}) scale(${knob})`}
          text-anchor="middle"
          dominant-baseline="central"
          data-testid={`measure-${m.id}`}
        >
          {m.text}
        </text>
      {/each}
      {#if selected.size > 1}
      <g
        transform={`translate(${selBox.turn.x} ${selBox.turn.y}) scale(${knob})`}
        class="rotate-handle"
        role="button"
        tabindex="-1"
        aria-label="Turn the selection"
        data-plane-role="rotate"
        data-testid="selection-rotate"
        onpointerdown={(e) => startGesture(e, 'turn')}
      >
        <circle r="2.8" class="rot-bg" />
        <path d="M -0.9 1.9 A 2.1 2.1 0 1 1 1.9 -0.9" class="rot-arrow" />
      </g>
      {/if}
      <g
        transform={`translate(${selBox.size.x} ${selBox.size.y}) rotate(${selBox.deg}) scale(${knob})`}
        class="size-handle"
        role="button"
        tabindex="-1"
        aria-label="Resize the selection"
        data-plane-role="resize"
        data-testid="selection-resize"
        onpointerdown={(e) => startGesture(e, 'size')}
      >
        <rect x="-2" y="-2" width="4" height="4" class="rot-bg" />
      </g>
    {/if}
    <!-- the running total in millimetres at each grid line, outside the bin; zoomed in, they
         stay at the edge of the view -->
    <g class="ruler" font-size={textMm} stroke-width={textMm / 4} data-testid="grid-mm">
      {#each vLines as x (x)}
        <text x={x} y={Math.min(height + textMm, inView.bottom - textMm)} text-anchor="middle" dominant-baseline="central">{+(x - vLines[0]).toFixed(1)}</text>
      {/each}
      {#each hLines as y (y)}
        <text x={Math.max(-textMm / 2, inView.x + textMm * 2.5)} y={y} text-anchor="end" dominant-baseline="central">{+(y - hLines[0]).toFixed(1)}</text>
      {/each}
      {#if bounded}
        <!-- the margin is kept inside the edge: it takes from the size, it adds nothing to it -->
        <path class="margin-span" d={`M 0 ${marginFoot} H ${inner.minX} m ${-inner.minX} ${-textMm / 2} v ${textMm} M ${inner.minX} ${marginFoot - textMm / 2} v ${textMm}`} />
        <text x={marginLeft} y={marginFoot} dominant-baseline="central" data-testid="margin-mm">margin {+inner.minX.toFixed(1)} mm per side</text>
      {/if}
    </g>
    {#if marquee}
      {@const area = bounds([marquee.from, marquee.to])}
      <rect
        class="selection-box"
        x={area.minX}
        y={area.minY}
        width={area.maxX - area.minX}
        height={area.maxY - area.minY}
      />
    {/if}

    {#each alignGuides as g, i (i)}
      <g data-testid="align-guide">
        <line
          class="align-glow"
          x1={g.axis === 'x' ? g.v : inner.minX}
          y1={g.axis === 'y' ? g.v : inner.minY}
          x2={g.axis === 'x' ? g.v : inner.maxX}
          y2={g.axis === 'y' ? g.v : inner.maxY}
        />
        <line
          class="align-guide"
          x1={g.axis === 'x' ? g.v : inner.minX}
          y1={g.axis === 'y' ? g.v : inner.minY}
          x2={g.axis === 'x' ? g.v : inner.maxX}
          y2={g.axis === 'y' ? g.v : inner.maxY}
        />
      </g>
    {/each}
  </svg>
</div>

<style>
  .plane {
    position: relative;
    width: 100%;
    height: 100%;
    min-height: 320px;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: 8px;
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .zoom {
    position: absolute;
    right: 0.6rem;
    bottom: 0.6rem;
    z-index: 4;
    display: flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.2rem 0.35rem;
    border: 1px solid var(--line-2);
    border-radius: var(--radius);
    background: var(--panel);
  }
  .zoom-level {
    min-width: 3.2rem;
    text-align: center;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    font-size: 0.85rem;
  }
  svg {
    width: 100%;
    height: 100%;
    max-height: 100%;
    user-select: none;
    touch-action: none;
    /* room for the toolbar that floats over the top, so the fit view is not under it */
    box-sizing: border-box;
    padding-top: 3.5rem;
  }
  /* Every stroke keeps one screen width: the plane is drawn in millimetres, so a stroke in
     mm would grow with the pane (0.6 mm was 2.4 px at 1920 and about 5 px on a wider
     monitor). The legacy app drew 1.5 px outlines. */

  .floor {
    fill: var(--elevated);
    stroke: var(--muted);
    stroke-width: 1;
    vector-effect: non-scaling-stroke;
  }
  .grid-line {
    stroke: var(--line);
    stroke-width: 1;
    vector-effect: non-scaling-stroke;
  }
  .ruler {
    fill: var(--muted);
    stroke: var(--bg);
    paint-order: stroke;
    pointer-events: none;
    user-select: none;
  }
  .ruler text {
    font-variant-numeric: tabular-nums;
  }
  .margin-span {
    fill: none;
    stroke: rgb(59, 158, 206);
    stroke-width: 1;
    vector-effect: non-scaling-stroke;
  }
  .keepout {
    fill: none;
    stroke: rgba(59, 158, 206, 0.45);
    stroke-width: 1;
    stroke-dasharray: 4 3;
    vector-effect: non-scaling-stroke;
    pointer-events: none;
  }
  /* The line a Ctrl drag or turn lined up on. */
  .bin-label {
    cursor: move;
  }
  .bin-label-text {
    fill: rgba(232, 238, 246, 0.92);
    user-select: none;
    pointer-events: auto;
  }
  .align-guide {
    stroke: rgba(255, 122, 178, 1);
    stroke-width: 1.25;
    stroke-dasharray: 7 4;
    vector-effect: non-scaling-stroke;
    pointer-events: none;
  }
  .align-glow {
    stroke: rgba(255, 122, 178, 0.22);
    stroke-width: 6;
    vector-effect: non-scaling-stroke;
    pointer-events: none;
  }
  /* A tool's margin band: fainter than the wall keep-out, dashed, never a target. */
  .margin-halo {
    fill: none;
    stroke: rgba(59, 158, 206, 0.28);
    stroke-width: 1;
    stroke-dasharray: 2 3;
    vector-effect: non-scaling-stroke;
    pointer-events: none;
  }
  /* A placed element reads as a dotted hairline: a solid outline was too loud. */
  .pocket {
    fill: rgba(59, 158, 206, 0.16);
    stroke: rgba(59, 158, 206, 0.55);
    stroke-width: 1;
    stroke-dasharray: 1 3;
    stroke-linecap: round;
    vector-effect: non-scaling-stroke;
  }
  .channel-rect {
    fill: rgba(245, 158, 11, 0.16);
    stroke: rgba(245, 158, 11, 0.55);
    stroke-width: 1;
    stroke-dasharray: 1 3;
    stroke-linecap: round;
    vector-effect: non-scaling-stroke;
  }
  .channel-rect.dragging {
    fill: rgba(245, 158, 11, 0.3);
    stroke-dasharray: none;
  }
  .pocket.dragging {
    fill: rgba(59, 158, 206, 0.3);
  }
  /* The element a hovered remove handle would take off the board: the same danger colour the
     handle turns, so the press's target is unmistakable. */
  .pocket.selected,
  .channel-rect.selected {
    stroke: var(--accent);
    stroke-dasharray: none;
  }
  .bin-label.selected .bin-label-text {
    fill: var(--accent);
  }
  .selection-box {
    fill: none;
    stroke: var(--accent);
    stroke-width: 1;
    stroke-dasharray: 5 3;
    vector-effect: non-scaling-stroke;
    pointer-events: none;
  }
  .size-handle {
    cursor: nwse-resize;
  }
  /* The browser's default focus ring on an SVG control is drawn in user units — 3 mm here,
     about 12 px — as a thick dark box around the element's bounding box. The plane marks
     keyboard focus with the element's own dotted outline instead. */
  .pocket:focus,
  .channel-rect:focus,
  .rotate-handle:focus,
  .size-handle:focus {
    outline: none;
  }
  .pocket:focus-visible {
    stroke: var(--accent);
  }
  .channel-rect:focus-visible {
    stroke: rgb(245, 158, 11);
  }
  .rotate-handle:focus-visible .rot-bg {
    stroke-width: 2.5;
  }
  .rot-readout {
    fill: var(--text);
    font-size: 3px;
    pointer-events: none;
    user-select: none;
  }
  .rot-bg {
    fill: var(--panel);
    stroke: var(--accent);
    stroke-width: 1.5;
    vector-effect: non-scaling-stroke;
  }
  .rot-arrow {
    fill: none;
    stroke: var(--accent);
    stroke-width: 1.5;
    stroke-linecap: round;
    vector-effect: non-scaling-stroke;
  }
  .rotate-handle:hover .rot-bg {
    fill: var(--accent);
  }
</style>

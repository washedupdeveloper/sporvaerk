<script lang="ts">
  import type { Cut, Placement, Point, Label } from '../lib/api';
  import {
    GRID_PITCH_MM,
    channelHalfExtent,
    clampPlacement,
    clipToInterior,
    dragPlacement,
    gridMm,
    interiorBounds,
    normaliseDegrees,
    outlineCentre,
    placedPoints,
    planeCursor,
    placedPoint,
    alignLines,
    alignSnap,
    ringAt,
    pointInRing,
    ringsOverlap,
    snapAngleTo,
    type AlignLine,
    planeViewBox,
    snapTurn,
    turnPlacement,
    type Grid,
    type Interior,
    type PlaneTarget,
  } from '../lib/layout';
  import { cutFootprint } from '../lib/holeShape';
  import { ringPath } from '../lib/trace';
  import {
    IDENTITY,
    MAX_ZOOM,
    MIN_ZOOM,
    ZOOM_STEP,
    panBy,
    zoomAbout,
    zoomTo,
    type ZoomState,
  } from '../lib/zoom';
  import {
    nudgeChannel,
    nudgePlacement,
    snapAndClamp,
    snapAndClampChannel,
  } from '../lib/layoutState';
  import { forget, prune, rememberMove, rememberNudge, type Prev } from '../lib/reset';

  /**
   * The 2D layout plane: the bin's grid drawn to scale, every placed tool as its own pocket
   * outline, with a drag grip, a quarter-turn handle and a remove handle on each tool.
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
    onplace,
    onnudge,
    onremove,
    channels = [],
    labels = [],
    handlesIn,
    onchannel,
    onlabel,
    onremovechannel,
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
    /** Each tool's handles (its finger hole centres) in the tool outline's own coordinates. */
    handlesIn?: Map<number, Point[]>;
    /** The stored tools by id: their outlines feed the drawn pockets. */
    tools: Map<number, Point[]>;
    /** The interior inset the API reported: the keep-out a pocket must stay inside, mm. */
    insetMm?: number;
    /** Snap a dropped pocket to this step in mm; 0 leaves it where it was released. */
    snapStep?: number;
    busy?: boolean;
    /** A new placement; the grid it belonged to travels with a reset so the restore is exact. */
    onplace: (placement: Placement, grid?: Grid | null) => void;
    /** An arrow-key nudge: the parent coalesces a burst into one request. */
    onnudge?: (placement: Placement) => void;
    onremove?: (toolId: number) => void;
    /** A channel moved (drag or arrow key): the next channel list. */
    onchannel?: (channels: Cut[]) => void;
    onlabel?: (labels: Label[]) => void;
    /** A channel's remove handle: take that channel off the board. */
    onremovechannel?: (index: number) => void;
  } = $props();

  const { width, height } = $derived(gridMm(grid));
  const inner = $derived(interior ?? interiorBounds(grid, insetMm));
  // The viewBox is the bin in millimetres plus a small margin so handles are reachable; the
  // zoom shows part of that box (see `planeViewBox`).
  const pad = 8;
  const box = $derived({ x: -pad, y: -pad, w: width + pad * 2, h: height + pad * 2 });
  /** The plane's zoom: the wheel zooms about the cursor, a drag on the floor pans, the buttons
   *  step about the centre. The trace editor's ZoomState, in millimetres over the base box:
   *  1 is the fit view. */
  let zoom = $state<ZoomState>({ ...IDENTITY });
  let panning = $state(false);
  let planeEl: HTMLDivElement | null = null;
  const viewBox = $derived(planeViewBox(zoom, box));
  const zoomPercent = $derived(Math.round(zoom.scale * 100));
  // A new grid is a new bin: back to the fit view.
  $effect(() => {
    void box;
    zoom = { ...IDENTITY };
  });

  const vLines = $derived(Array.from({ length: Math.floor(grid.x) + 1 }, (_, i) => i * GRID_PITCH_MM));
  const hLines = $derived(Array.from({ length: Math.floor(grid.y) + 1 }, (_, i) => i * GRID_PITCH_MM));

  let svg: SVGSVGElement | null = null;
  /** A pointer position in the plane's millimetres (the viewBox frame). */
  let dragging = $state<{ toolId: number; start: Point; startPlacement: Placement } | null>(null);
  let dragPreview = $state<Placement | null>(null);
  /** The alignment guides the last drag or turn lined up on (Ctrl). */
  let alignGuides = $state<AlignLine[]>([]);
  /** A turn drag: the tool, its centre, the pointer at the start and the rotation it began at.
   *  `moved` separates a drag from a click, which still turns a quarter turn. */
  let rotating = $state<{
    toolId: number;
    centre: Point;
    startPt: Point;
    startAngle: number;
    base: number;
    moved: boolean;
  } | null>(null);
  let rotPreview = $state<Placement | null>(null);
  /** A channel drag: its index, the pointer start and the channel at the start. */
  let dragChannel = $state<{ index: number; start: Point; startCut: Cut } | null>(null);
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
  /** What a hovered remove handle would take off the board: that element is highlighted so the
   *  press's target is unmistakable. */
  let doomed = $state<{ kind: 'tool' | 'channel'; id: number } | null>(null);
  /** Where each element was before its last move, so a reset can put it back. */
  let lastTools = $state<Prev<{ p: Placement; grid: Grid }>>({});
  let lastChannels = $state<Prev<Cut>>({});
  /** When each element was last nudged, so a burst of nudges remembers one start position. */
  const nudgedAt: Record<string, number> = {};
  // A drag wins over the target, and a generating bin promises nothing (busy -> default).
  const cursor = $derived(
    panning
      ? 'grabbing'
      : planeCursor(hover, dragging !== null || dragChannel !== null || rotating !== null, busy),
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

  const shown = $derived(
    placements.map((p) => {
      if (dragging && dragging.toolId === p.tool_id && dragPreview) return dragPreview;
      if (rotating && rotating.toolId === p.tool_id && rotPreview) return rotPreview;
      return p;
    }),
  );
  // Every placed tool's drawn geometry, computed once per change (a draw-time const tag is
  // deprecated in runes mode).
  const items = $derived(
    shown.map((p) => {
      // the ring the API cut for this tool, moved to where the plane draws it; the traced
      // outline is the fallback until an answer has arrived
      const r = pocketRings.get(p.tool_id);
      const pts =
        r && r.ring.length >= 3
          ? ringAt(r.ring, r.at, p)
          : placedPoints(tools.get(p.tool_id) ?? [], p);
      // the tool's margin band: the ring the API keeps clear around it, moved with the preview
      const margin = r && r.margin.length >= 3 ? ringAt(r.margin, r.at, p) : [];
      const a = anchors(pts);
      // the drawn pocket is the ring the geometry cuts: clipped to the interior keep-out
      return { p, pts, margin, clip: clipToInterior(pts, inner), c: a.c, rot: a.rot, reset: a.reset, rem: a.rem };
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

  /** Snap window for Ctrl alignment, mm. */
  const ALIGN_MM = 3;

  /** A tool's handles — its finger hole centres — in the layout frame. */
  function handles(toolId: number, p: Placement): Point[] {
    const outline = tools.get(toolId) ?? [];
    return (handlesIn?.get(toolId) ?? []).map((h) => placedPoint(h, outline, p));
  }

  /** Every line the dragged tool can line up with: the other tools' centres, edges and
   *  handles, the channels' centres and the bin's interior edges and centre. */
  function alignTargets(skip: number): AlignLine[] {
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
      if (it.p.tool_id === skip) continue;
      out.push(...alignLines(it.pts, handles(it.p.tool_id, it.p)));
    }
    for (const c of channels) {
      out.push({ axis: 'x', v: c.x }, { axis: 'y', v: c.y });
    }
    for (const l of labels) {
      out.push({ axis: 'x', v: l.x_mm }, { axis: 'y', v: l.y_mm });
    }
    return out;
  }

  function startDrag(e: PointerEvent, placement: Placement) {
    if (busy) return;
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
    if (busy) return;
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
      ? clampPlacement({ ...p, rotation_deg: deg }, grid, tools.get(p.tool_id) ?? [], insetMm)
      : p;
  }

  function endRotate(e: PointerEvent, cancelled = false) {
    const r = rotating;
    if (!r) return;
    (e.currentTarget as Element).releasePointerCapture?.(e.pointerId);
    const preview = rotPreview;
    rotating = null;
    rotPreview = null;
    if (cancelled) return;
    const p = placements.find((q) => q.tool_id === r.toolId);
    if (!p) return;
    if (!r.moved) {
      // a click: the quarter turn the handle always gave
      const turned = turnPlacement(p, 90, grid, tools.get(p.tool_id) ?? [], insetMm);
      lastTools = rememberMove(lastTools, p.tool_id, { p, grid });
      onplace(turned);
      return;
    }
    if (!preview || preview.rotation_deg === p.rotation_deg) return;
    lastTools = rememberMove(lastTools, p.tool_id, { p, grid });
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
      zoom = zoomAbout(zoom, factor, pt.x - box.x, pt.y - box.y, box.w, box.h);
    };
    el.addEventListener('wheel', onwheel, { passive: false });
    return () => el.removeEventListener('wheel', onwheel);
  });

  /** A press on the floor — not on a pocket, channel or handle — drags the view. */
  function startPan(e: PointerEvent) {
    if (e.button !== 0) return;
    if ((e.target as Element | null)?.closest('[data-plane-role]')) return;
    e.preventDefault();
    const from = zoom;
    const start = toMm(e);
    const target = e.currentTarget as Element;
    panning = true;
    target.setPointerCapture?.(e.pointerId);
    const move = (ev: PointerEvent) => {
      const now = toMm(ev);
      zoom = panBy(from, now.x - start.x, now.y - start.y, box.w, box.h);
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
    zoom = zoomTo(zoom, zoom.scale * ZOOM_STEP, box.w, box.h);
  }

  function zoomOut() {
    zoom = zoomTo(zoom, zoom.scale / ZOOM_STEP, box.w, box.h);
  }

  function resetZoom() {
    zoom = { ...IDENTITY };
  }

  function startLabelRotate(e: PointerEvent, index: number) {
    if (busy) return;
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
    const next = r.moved ? preview : { ...l, rotation_deg: normaliseDegrees(l.rotation_deg + 90) };
    if (next.rotation_deg === l.rotation_deg) return;
    onlabel?.(labels.map((x, i) => (i === r.index ? next : x)));
  }

  function labelAt(i: number): Label | null {
    return dragLabel && dragLabel.index === i && labelPreview ? labelPreview : (labels[i] ?? null);
  }

  const shownLabels = $derived(
    labels.map((l, i) => {
      if (rotatingLabel && rotatingLabel.index === i && labelRotPreview) return labelRotPreview;
      return labelAt(i) ?? l;
    }),
  );

  function startLabelDrag(e: PointerEvent, index: number) {
    if (busy) return;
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
    if (e.ctrlKey || e.metaKey) {
      const snap = alignSnap(alignLines([{ x, y }], []), alignTargets(-1), ALIGN_MM);
      x += snap.dx;
      y += snap.dy;
      guides = snap.guides;
    }
    // the tool margin: a label stops at another tool's band, like a dragged tool does
    const blocked = items.some(
      (it) => it.margin.length >= 3 && pointInRing({ x, y }, it.margin),
    );
    if (blocked) return;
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
    // Shift locks the move to its dominant axis; Ctrl lines it up with the other objects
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
    if (e.ctrlKey || e.metaKey) {
      const ring0 = pocketRings.get(d.toolId);
      const ring = ring0 && ring0.ring.length >= 3 ? ringAt(ring0.ring, ring0.at, cand) : [];
      const snap = alignSnap(
        alignLines(ring, handles(cand.tool_id, cand)),
        alignTargets(d.toolId),
        ALIGN_MM,
      );
      if (snap.dx !== 0 || snap.dy !== 0) {
        cand = { ...cand, x_mm: cand.x_mm + snap.dx, y_mm: cand.y_mm + snap.dy };
      }
      guides = snap.guides;
    }
    alignGuides = guides;
    // the tool margin: a dragged tool stops at another tool's band
    const mine = pocketRings.get(d.toolId);
    if (mine && mine.margin.length >= 3) {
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
    dragging = null;
    alignGuides = [];
    dragPreview = null;
    if (!released) return;
    // snap at the drop, then clamp: the clamp has the last word at the wall
    const final = snapAndClamp(
      released,
      grid,
      tools.get(d.toolId) ?? [],
      insetMm,
      snapStep,
    );
    if (final.x_mm !== d.startPlacement.x_mm || final.y_mm !== d.startPlacement.y_mm) {
      lastTools = rememberMove(lastTools, d.toolId, { p: d.startPlacement, grid });
      onplace(final);
    }
  }

  /** The channel list as drawn, with its footprint: the dragged one follows the pointer. */
  const shownChannels = $derived(
    channels.map((c, i) => {
      const cut =
        dragChannel && dragChannel.index === i && channelPreview ? channelPreview : c;
      // the channel's footprint ring, clipped to the interior keep-out: the shape the cut makes
      return { ch: cut, half: channelHalfExtent(cut), ring: clipToInterior(cutFootprint(cut), inner) };
    }),
  );

  function startChannelDrag(e: PointerEvent, index: number) {
    if (busy) return;
    e.preventDefault();
    (e.currentTarget as SVGElement).focus?.();
    (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
    dragChannel = { index, start: toMm(e), startCut: channels[index] };
    channelPreview = channels[index];
  }

  function moveChannelDrag(e: PointerEvent) {
    const d = dragChannel;
    if (!d) return;
    const now = toMm(e);
    const moved = {
      ...d.startCut,
      x: d.startCut.x + (now.x - d.start.x),
      y: d.startCut.y + (now.y - d.start.y),
    };
    // live preview clamped to the keep-out (the API's rule)
    channelPreview = snapAndClampChannel(moved, grid, insetMm, 0);
  }

  function endChannelDrag(e: PointerEvent) {
    const d = dragChannel;
    if (!d) return;
    (e.currentTarget as Element).releasePointerCapture?.(e.pointerId);
    const released = channelPreview;
    dragChannel = null;
    channelPreview = null;
    if (!released) return;
    const final = snapAndClampChannel(released, grid, insetMm, snapStep);
    const next = channels.map((c, i) => (i === d.index ? final : c));
    if (final.x !== d.startCut.x || final.y !== d.startCut.y) {
      lastChannels = rememberMove(lastChannels, d.index, d.startCut);
      onchannel?.(next);
    }
  }

  /** Arrows nudge the focused channel 0.5 mm (2 mm with Shift), clamped. */
  function nudgeChannelKey(e: KeyboardEvent, index: number) {
    if (busy) return;
    const cut = channels[index];
    const next = nudgeChannel(cut, e.key, e.shiftKey, grid, insetMm);
    if (next.x === cut.x && next.y === cut.y) return;
    e.preventDefault();
    lastChannels = rememberNudge(lastChannels, index, cut, sinceNudge(`c${index}`));
    onchannel?.(channels.map((c, i) => (i === index ? next : c)));
  }

  /** Arrows nudge the focused placed tool: 0.5 mm, 2 mm with Shift, clamped to the keep-out. */
  function nudgeKey(e: KeyboardEvent, placement: Placement) {
    if (busy) return;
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
      { p: placement, grid },
      sinceNudge(`t${placement.tool_id}`),
    );
    (onnudge ?? onplace)(next);
  }

  /** Milliseconds since this element was last nudged, or null when it was not nudged. */
  function sinceNudge(key: string): number | null {
    const at = nudgedAt[key];
    nudgedAt[key] = Date.now();
    return at === undefined ? null : Date.now() - at;
  }

  /** Put a placed tool back where it was before its last move. */
  function resetTool(toolId: number) {
    const prev = lastTools[toolId];
    if (!prev) return;
    lastTools = forget(lastTools, toolId);
    onplace(prev.p, prev.grid);
  }

  /** Put a channel back where it was before its last move. */
  function resetChannel(index: number) {
    const prev = lastChannels[index];
    if (!prev) return;
    lastChannels = forget(lastChannels, index);
    onchannel?.(channels.map((c, i) => (i === index ? prev : c)));
  }

  // An element that left the board has nothing to go back to.
  $effect(() => {
    lastTools = prune(lastTools, placements.map((p) => p.tool_id));
    lastChannels = prune(lastChannels, channels.map((_, i) => i));
  });

  /** The handles hug the tool's own bounding box, both on its right edge, a quarter and
   *  three quarters down. A tall outline's circumradius sits far outside it, so the handles
   *  would drift onto a neighbouring tool. */
  function anchors(pts: Point[]): { c: Point; rot: Point; reset: Point; rem: Point } {
    const c = outlineCentre(pts);
    if (pts.length === 0) return { c, rot: c, reset: c, rem: c };
    const minY = Math.min(...pts.map((q) => q.y));
    const maxY = Math.max(...pts.map((q) => q.y));
    const maxX = Math.max(...pts.map((q) => q.x));
    const h = maxY - minY;
    return {
      c,
      rot: { x: maxX + 5, y: minY + h * 0.25 },
      reset: { x: maxX + 5, y: minY + h * 0.5 },
      rem: { x: maxX + 5, y: minY + h * 0.75 },
    };
  }
</script>

<div class="plane" data-testid="layout-plane" bind:this={planeEl}>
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
      disabled={zoom.scale === 1}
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
    onpointerdown={startPan}
    onpointermove={hoverAt}
    onpointerleave={() => (hover = null)}
  >
    <!-- the bin floor -->
    <rect x="0" y="0" width={width} height={height} class="floor" rx="2" />
    <!-- the grid at its pitch -->
    {#each vLines as x (x)}
      <line x1={x} y1="0" x2={x} y2={height} class="grid-line" />
    {/each}
    {#each hLines as y (y)}
      <line x1="0" y1={y} x2={width} y2={y} class="grid-line" />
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
            class={`pocket${dragging?.toolId === it.p.tool_id ? ' dragging' : ''}${
              doomed?.kind === 'tool' && doomed.id === it.p.tool_id ? ' doomed' : ''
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
        <!-- the grip: the whole pocket is the handle, this marks its centre -->
        <circle cx={it.c.x} cy={it.c.y} r={1.6 / zoom.scale} class="grip" pointer-events="none" />
        <!-- the turn handle: drag to any angle (it snaps near a quarter turn), click for 90° -->
        <g
          transform={`translate(${it.rot.x} ${it.rot.y}) scale(${1 / zoom.scale})`}
          class="rotate-handle"
          role="button"
          tabindex="0"
          aria-label="Turn the placed tool: drag to any angle, click for a quarter turn"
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
        {#if rotating && rotating.toolId === it.p.tool_id}
          <text
            class="rot-readout"
            transform={`translate(${it.rot.x} ${it.rot.y}) scale(${1 / zoom.scale})`}
            y={-5}
            text-anchor="middle"
            data-testid={`turn-readout-${it.p.tool_id}`}
          >
            {Math.round(it.p.rotation_deg)}°
          </text>
        {/if}
        {#if lastTools[it.p.tool_id]}
          <!-- the reset handle: back to where the tool was before its last move -->
          <g
            transform={`translate(${it.reset.x} ${it.reset.y}) scale(${1 / zoom.scale})`}
            class="reset-handle"
            role="button"
            tabindex="0"
            aria-label="Reset the placed tool to where it was before the last move"
            data-plane-role="reset"
            data-testid={`reset-${it.p.tool_id}`}
            onpointerdown={(e) => {
              e.preventDefault();
              if (!busy) resetTool(it.p.tool_id);
            }}
          >
            <circle r="2.8" class="reset-bg" />
            <path d="M 0.9 1.9 A 2.1 2.1 0 1 0 -1.9 -0.9" class="reset-arrow" />
          </g>
        {/if}
        <!-- the remove handle, below the turn handle on the same edge -->
        <g
          transform={`translate(${it.rem.x} ${it.rem.y}) scale(${1 / zoom.scale})`}
          class="remove-handle"
          role="button"
          tabindex="0"
          aria-label="Remove the placed tool"
          data-plane-role="remove"
          data-testid={`remove-${it.p.tool_id}`}
          onpointerenter={() => (doomed = { kind: 'tool', id: it.p.tool_id })}
          onpointerleave={() => (doomed = null)}
          onpointerdown={(e) => {
            e.preventDefault();
            if (!busy) onremove?.(it.p.tool_id);
          }}
        >
          <circle r="2.8" class="rem-bg" />
          <path d="M -1.2 -1.2 L 1.2 1.2 M 1.2 -1.2 L -1.2 1.2" class="rem-x" />
        </g>
      </g>
    {/each}

    <!-- the channels sit above the pockets, so a press on an overlap grabs the channel -->
    {#each shownChannels as { ch, half, ring }, i (i)}
      <g class="channel" data-testid={`channel-${i}`}>
        {#if ring.length >= 3}
          <path
            d={ringPath(ring)}
            class={`channel-rect${dragChannel?.index === i ? ' dragging' : ''}${
              doomed?.kind === 'channel' && doomed.id === i ? ' doomed' : ''
            }`}
            role="button"
            tabindex="0"
            aria-label={`Move the channel at ${ch.x.toFixed(1)}, ${ch.y.toFixed(1)} mm`}
            aria-keyshortcuts="ArrowLeft ArrowRight ArrowUp ArrowDown"
            data-plane-role="channel"
            onpointerdown={(e) => startChannelDrag(e, i)}
            onpointermove={moveChannelDrag}
            onpointerup={endChannelDrag}
            onpointercancel={endChannelDrag}
            onkeydown={(e) => nudgeChannelKey(e, i)}
          />
        {/if}
        <g transform={`translate(${ch.x} ${ch.y}) rotate(${ch.rotation ?? 0})`}>
          <circle
            cx="0"
            cy="0"
            r={1.6 / zoom.scale}
            class="grip"
            pointer-events="none"
            data-testid={`channel-grip-${i}`}
          />
        </g>
      </g>
      <!-- the remove handle: take the channel off the board -->
      <g
        transform={`translate(${ch.x + half.x + 5} ${ch.y + 9}) scale(${1 / zoom.scale})`}
        class="remove-handle"
        role="button"
        tabindex="0"
        aria-label="Remove the channel"
        data-plane-role="remove"
        data-testid={`channel-remove-${i}`}
        onpointerenter={() => (doomed = { kind: 'channel', id: i })}
        onpointerleave={() => (doomed = null)}
        onpointerdown={(e) => {
          e.preventDefault();
          if (!busy) onremovechannel?.(i);
        }}
      >
        <circle r="2.8" class="rem-bg" />
        <path d="M -1.2 -1.2 L 1.2 1.2 M 1.2 -1.2 L -1.2 1.2" class="rem-x" />
      </g>
      {#if lastChannels[i]}
        <!-- the reset handle: back to where the channel was before its last move -->
        <g
          transform={`translate(${ch.x + half.x + 5} ${ch.y}) scale(${1 / zoom.scale})`}
          class="reset-handle"
          role="button"
          tabindex="0"
          aria-label="Reset the channel to where it was before the last move"
          data-plane-role="reset"
          data-testid={`channel-reset-${i}`}
          onpointerdown={(e) => {
            e.preventDefault();
            if (!busy) resetChannel(i);
          }}
        >
          <circle r="2.8" class="reset-bg" />
          <path d="M 0.9 1.9 A 2.1 2.1 0 1 0 -1.9 -0.9" class="reset-arrow" />
        </g>
      {/if}
    {/each}

    {#each shownLabels as cur, i (i)}
      <g
        class="bin-label"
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
        <g
          class="rotate-handle label-rotate"
          role="button"
          tabindex="0"
          aria-label="Turn the label"
          data-testid={`label-rotate-${i}`}
          transform={`translate(${cur.x_mm} ${cur.y_mm - cur.size_mm * 1.3}) scale(${1 / zoom.scale})`}
          onpointerdown={(e) => startLabelRotate(e, i)}
          onpointermove={moveLabelRotate}
          onpointerup={(e) => endLabelRotate(e)}
          onpointercancel={(e) => endLabelRotate(e, true)}
        >
          <circle r="2.8" class="rot-bg" />
          <path d="M -0.9 1.9 A 2.1 2.1 0 1 1 1.9 -0.9" class="rot-arrow" />
        </g>
      </g>
    {/each}

    {#each alignGuides as g (`${g.axis}${g.v}`)}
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
  }
  /* Every stroke keeps one screen width: the plane is drawn in millimetres, so a stroke in
     mm would grow with the pane (0.6 mm was 2.4 px at 1920 and about 5 px on a wider
     monitor). The legacy app drew 1.5 px outlines. */
  .floor {
    fill: #1b2534;
    stroke: rgba(255, 255, 255, 0.12);
    stroke-width: 1;
    vector-effect: non-scaling-stroke;
  }
  .grid-line {
    stroke: rgba(255, 255, 255, 0.08);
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
  .pocket.doomed,
  .channel-rect.doomed {
    fill: rgba(255, 138, 128, 0.24);
    stroke: var(--danger);
    stroke-dasharray: none;
  }
  /* The browser's default focus ring on an SVG control is drawn in user units — 3 mm here,
     about 12 px — as a thick dark box around the element's bounding box. The plane marks
     keyboard focus with the element's own dotted outline instead. */
  .pocket:focus,
  .channel-rect:focus,
  .rotate-handle:focus,
  .reset-handle:focus,
  .remove-handle:focus {
    outline: none;
  }
  .pocket:focus-visible {
    stroke: var(--accent);
  }
  .channel-rect:focus-visible {
    stroke: rgb(245, 158, 11);
  }
  .rotate-handle:focus-visible .rot-bg,
  .reset-handle:focus-visible .reset-bg,
  .remove-handle:focus-visible .rem-bg {
    stroke-width: 2.5;
  }
  .rot-readout {
    fill: var(--text);
    font-size: 3px;
    pointer-events: none;
    user-select: none;
  }
  .grip {
    fill: var(--accent);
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
  .rem-bg {
    fill: var(--panel);
    stroke: var(--danger);
    stroke-width: 1.5;
    vector-effect: non-scaling-stroke;
  }
  .rem-x {
    fill: none;
    stroke: var(--danger);
    stroke-width: 1.5;
    stroke-linecap: round;
    vector-effect: non-scaling-stroke;
  }
  .remove-handle:hover .rem-bg {
    fill: var(--danger);
  }
  .remove-handle:hover .rem-x {
    stroke: var(--panel);
  }
  .reset-bg {
    fill: var(--panel);
    stroke: var(--muted);
    stroke-width: 1.5;
    vector-effect: non-scaling-stroke;
  }
  .reset-arrow {
    fill: none;
    stroke: var(--muted);
    stroke-width: 1.5;
    stroke-linecap: round;
    vector-effect: non-scaling-stroke;
  }
  .reset-handle:hover .reset-bg {
    fill: var(--muted);
  }
  .reset-handle:hover .reset-arrow {
    stroke: var(--panel);
  }
</style>

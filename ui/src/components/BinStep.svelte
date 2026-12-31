<script lang="ts">
  import { onDestroy, tick, untrack } from 'svelte';
  import { latestVersions, versionsOf } from '../lib/home';
  import type { Label } from '../lib/api';
  import {
    createBin,
    realId,
    deleteBin,
    layoutBin,
    layoutRings,
    listBins,
    setFingerHoles,
    straightenTool,
    turnTool,
    updateBin,
    type BinOptions,
    type BinResult,
    type Cut,
    type Placement,
    type Point,
    type SavedBin,
    type Tool,
  } from '../lib/api';
  import {
    activeForPlacements,
    addToolToBoard,
    buildToolRows,
    flushBinWrites,
    isToolInBin,
    queueBinWrite,
    seedNewBinPlacements,
    type BinStart,
    withCount,
    withInstances,
  } from '../lib/binTools';
  import { matchBinShortcut } from '../lib/binShortcuts';
  import { bounds, shiftInside } from '../lib/selection';
  import { ringPath } from '../lib/trace';
  import type { Picked, PlaneItems, SelectAction } from '../lib/selection';
  import { formatBinInfo, outlineBox } from '../lib/outline';
  import { alignedNote } from '../lib/summary';
  import {
    cutFootprint,
    HOLE_SHAPES,
    cutCornerRadius,
    cutHeight,
    cutWidth,
    cutWithShape,
    shapeLabel,
    sizedByRadius,
    type HoleShape,
  } from '../lib/holeShape';
  import {
    placedPoints,
    normaliseDegrees,
    GRID_PITCH_MM,
    clampChannelCentre,
    clampPlacement,
    gridCentre,
    parseGrid,
    parseInset,
    parseInterior,
    parsePlacements,
    type Grid,
  } from '../lib/layout';
  import {
    fingerHoleAt,
    binBody,
    carryPinnedChannels,
    gridFor,
    modeFor,
    sameBoard,
    seedPlacement,
    upsertPlacement,
    type BoardSnapshot,
  } from '../lib/layoutState';
  import {
    canRedoBoard,
    canUndoBoard,
    currentBoard,
    recordBoard,
    recordDiscard,
    redoBoard,
    sameBoardState,
    startBoardHistory,
    undoBoard,
    type BoardHistory,
    type BoardState,
  } from '../lib/binHistory';
  import {
    CHAMFER_RANGE,
    CLEARANCE_RANGE,
    HEIGHT_UNITS_RANGE,
    MARGIN_RANGE,
    PADDING_RANGE,
    PARAM_HINTS,
    TURN_RANGE,
    baseSummary,
    boardSummary,
    cutoutSummary,
    depthSlider,
    dimensionsSummary,
    parseMaxDepth,
    profileSummary,
    toolSummary,
  } from '../lib/drawer';
  import BinPlanePill from './BinPlanePill.svelte';
  import BinViewer from './BinViewer.svelte';
  import HelpTip from './HelpTip.svelte';
  import ImportTools from './ImportTools.svelte';
  import LayoutPlane from './LayoutPlane.svelte';
  import ProfileEditor from './ProfileEditor.svelte';
  import ToolThumb from './ToolThumb.svelte';
  import SliderField from './SliderField.svelte';

  let {
    tool,
    tools = [],
    busy,
    initialBin = null,
    start,
    onentry,
    onupdated,
    onselect,
  }: {
    tool: Tool | null;
    /** Every stored tool: the drawer lists the ones with outlines for this bin. */
    tools?: Tool[];
    busy: boolean;
    /** Optional pre-built bin (fallback when start is omitted). */
    initialBin?: BinResult | null;
    /** How this bin session opens or resumes across view stops. */
    start?: BinStart | null;
    onentry?: (next: BinStart) => void;
    onupdated: (tool: Tool) => void;
    /** Make another tool the active one for per-tool settings (without reloading the board). */
    onselect?: (id: number) => void;
  } = $props();

  /** The outline's turn: degrees clockwise, posted to the tool, and the API's last word. */
  let turnDeg = $state('0');
  let turnBusy = $state(false);
  let turnNote = $state<string | null>(null);
  let turnError = $state<string | null>(null);
  let error = $state<string | null>(null);
  let binResult = $state<BinResult | null>(null);
  /** The rings the API cut, by tool id, with the placement each was cut for. The plane draws
   *  these, so a pocket is drawn grown by its clearance and clipped, not as the outline. */
  let pocketRings = $state<
    Map<number, { ring: Point[]; margin: Point[]; at: Placement }>
  >(new Map());
  let generating = $state(false);

  /** The settings drawer: collapsible to a narrow rail so the panes take the full width. */
  let drawerOpen = $state(true);

  /** The board: every placed tool, and the grid the API answered for it. */
  let grid = $state<Grid | null>(null);
  let placements = $state<Placement[]>([]);
  /** Bin-level finger channels: a scoop that spans several pockets, so it sits on the board. */
  let channels = $state<Cut[]>([]);
  let labels = $state<Label[]>([]);
  /** Undo/redo over the board: one snapshot per committed change (grid, placements, channels, options). */
  let boardHistory = $state<BoardHistory | null>(null);
  let historyBusy = $state(false);
  /** A request sequence number: a stale answer must not overwrite a newer board. */
  let seq = 0;
  /** Replays the last failed layout, lookup, or delete. */
  let retryOp = $state<(() => void) | null>(null);
  /** Snap a dropped tool to this step (0 = off). */
  let snapStep = $state(0);
  /** The step the G key restores when snap is off. */
  let lastSnap = $state(1);
  /** Alignment guides while dragging: a preference of this browser, not part of the bin. */
  let align = $state(localStorage.getItem('sporvaerk-align') !== 'off');
  function toggleAlign() {
    align = !align;
    localStorage.setItem('sporvaerk-align', align ? 'on' : 'off');
  }
  /** Which the plane's grid measures, the whole bin or inside the margin: also a preference. */
  let bounded = $state(localStorage.getItem('sporvaerk-grid') === 'inside');
  function toggleBounded() {
    bounded = !bounded;
    localStorage.setItem('sporvaerk-grid', bounded ? 'inside' : 'total');
  }
  /** Whether the plane's ? key list is open. */
  let pillHelp = $state(false);
  let loaded = $state(false);
  let holesBusy = $state(false);
  let plane = $state<{
    addFingerHole: (at: Point, shape: HoleShape) => void;
    select: (action: SelectAction) => void;
  }>();
  /** The finger hole shapes; a right click (`screen`, `picked`) adds the layout actions. */
  let addMenu = $state<{
    at: Point;
    screen?: Point;
    picked?: Picked;
    editText?: () => void;
    box?: () => void;
    /** Whether the right click's Add Notch list is dropped down. */
    notch?: boolean;
  } | null>(null);
  /** The layout actions of a right click; one that does not apply is shown, greyed. */
  const menuRows = $derived.by(() => {
    const s = addMenu?.picked;
    if (!addMenu || !s) return [];
    const { at, editText, box } = addMenu;
    const act = (action: SelectAction) => () => plane?.select(action);
    return [
      ...(editText ? [{ label: 'Edit text', run: editText }] : []),
      ...(box ? [{ label: 'Reposition in its box…', run: box }] : []),
      { label: 'Group', keys: 'Ctrl G', off: s.count < 2, run: act('group') },
      { label: 'Ungroup', keys: 'Ctrl Shift G', off: !s.grouped, run: act('ungroup') },
      { label: 'Original size', off: !s.resized, run: act('size') },
      { label: 'Reset position', keys: 'R', off: !s.moved, run: act('reset') },
      { label: 'Remove', keys: 'Del', off: s.count === 0, run: act('remove') },
      ...(s.dropHole ? [{ label: 'Remove notch', run: s.dropHole }] : []),
      { label: 'Select all', keys: 'Ctrl A', line: true, run: act('all') },
      { label: 'Add label here', run: () => addLabel(at) },
      { label: 'Recenter', run: () => void fit() },
    ];
  });
  let menuHeight = $state(0);
  /** A label whose text is being typed on the plane, and where the box sits on screen. */
  let labelEdit = $state<{ index: number; x: number; y: number } | null>(null);

  const labelAt = (event: Event) =>
    (event.target as Element).closest('[data-plane-role="label"]')?.getAttribute('data-key');

  function editLabel(event: MouseEvent) {
    const key = labelAt(event);
    if (key && !planeBusy) {
      labelEdit = { index: Number(key.slice(1)), x: event.clientX, y: event.clientY };
    }
  }

  function commitLabel(text: string) {
    if (!labelEdit) return;
    const { index } = labelEdit;
    labelEdit = null;
    // an emptied box leaves the label as it was: the API takes no blank text
    if (!text.trim() || !labels[index] || text === labels[index].text) return;
    void setLabels(labels.map((l, k) => (k === index ? { ...l, text } : l)));
  }
  let addMenuEl = $state<HTMLDivElement>();
  const planeBusy = $derived(!loaded || generating || holesBusy || historyBusy || turnBusy);

  $effect(() => {
    if (planeBusy || !plane) addMenu = null;
  });
  $effect(() => {
    if (addMenu) addMenuEl?.querySelector<HTMLButtonElement>('button:not(:disabled)')?.focus();
  });

  function toggleAddMenu() {
    if (!plane || !grid || planeBusy) return;
    addMenu = addMenu && !addMenu.screen ? null : { at: gridCentre(grid) };
  }

  function openAddMenu(at: Point, event: MouseEvent, picked: Picked) {
    const key = labelAt(event);
    const editText = key ? () => editLabel(event) : undefined;
    const under = (event.target as Element).closest('[data-key^="t"]')?.getAttribute('data-key');
    const box = under ? () => void openBox(realId(Number(under.slice(1)))) : undefined;
    addMenu = { at, screen: { x: event.clientX, y: event.clientY }, picked, editText, box };
  }

  function dismissAddMenu(event: PointerEvent) {
    const target = event.target as Element | null;
    if (addMenu && !target?.closest('[data-testid="finger-hole-menu"], [data-testid="pill-channel"]')) {
      addMenu = null;
    }
  }

  function chooseHole(shape: HoleShape) {
    if (!addMenu) return;
    const { at } = addMenu;
    addMenu = null;
    plane?.addFingerHole(at, shape);
  }

  function chooseAction(run: () => void) {
    addMenu = null;
    run();
  }

  /** A small drawing of a finger hole shape, as an SVG path and the box around it. */
  function shapeIcon(shape: HoleShape) {
    const ring = cutFootprint(fingerHoleAt({ x: 0, y: 0 }, shape));
    const { minX, minY, maxX, maxY } = bounds(ring);
    const side = Math.max(maxX - minX, maxY - minY) * 1.15;
    return { d: ringPath(ring), box: `${-side / 2} ${-side / 2} ${side} ${side}` };
  }
  /** An arrow-key burst coalesces into one request (trailing debounce). */
  let nudgeTimer = $state.raw<ReturnType<typeof setTimeout> | null>(null);
  /** A drag or typing in a setting coalesces into one rebuild (trailing debounce). */
  let marginTimer = $state.raw<ReturnType<typeof setTimeout> | null>(null);

  interface BoardCtx {
    savedBinId: number | null;
    lastSaved: BoardSnapshot | null;
    dirty: boolean;
    live: boolean;
  }

  let binName = $state('');
  let saveState = $state<'idle' | 'saving' | 'saved' | 'failed'>('idle');
  let saveTimer: ReturnType<typeof setTimeout> | null = null;
  let inflightBuild: Promise<boolean> | null = null;
  let ctx: BoardCtx = { savedBinId: null, lastSaved: null, dirty: false, live: true };
  let destroyed = false;

  function nextCtx(dirty = false, savedBinId: number | null = null): BoardCtx {
    ctx.live = false;
    ctx = { savedBinId, lastSaved: null, dirty, live: true };
    return ctx;
  }

  function syncEntry(
    target = ctx,
    activeId: number | null = tool?.id ?? activeForPlacements(placements, null),
  ) {
    if (!target.live || activeId === null) return;
    if (target.savedBinId !== null) {
      onentry?.({ kind: 'saved', binId: target.savedBinId, toolId: activeId });
    } else if (target.dirty) {
      onentry?.({ kind: 'new', toolIds: placements.map((p) => realId(p.tool_id)), activeId });
    }
  }

  // Bin options: the defaults are the backend's (lip + magnets on, depth 20, clearance 1).
  let heightUnits = $state('4');
  let cutoutDepth = $state('20');
  let clearance = $state('1');
  let chamfer = $state('0');
  let padding = $state('0');
  let margin = $state('5');
  let magnets = $state(true);
  let lip = $state(true);
  const TOO_SMALL = 'The tools do not fit this fixed size. Make it bigger, or let it resize to fit.';
  /** A fixed bin keeps its grid: only Fit grid or a typed size changes it. */
  let fixedSize = $state(false);
  /** Tools push each other apart; off lets them overlap. */
  let collide = $state(true);

  /** Position and shape fields in the cut's stored frame. */
  const HOLE_PLACE = [
    ['x', 'Across (mm)'],
    ['y', 'Along (mm)'],
    ['rotation', 'Angle (°)'],
    ['corner_radius', 'Corner (mm)'],
  ] as const;

  // The tool's finger holes (the Tool group's list): a change posts the whole list.
  let holesError = $state<string | null>(null);
  const holes = $derived(tool?.finger_holes ?? []);

  /** By placement id: every copy of a tool shares what the tool has. */
  function byPlacement<T>(of: (t: Tool) => T): Map<number, T> {
    const map = new Map(tools.map((t) => [t.id, of(t)]));
    for (const p of placements) {
      const value = map.get(realId(p.tool_id));
      if (value !== undefined) map.set(p.tool_id, value);
    }
    return map;
  }
  const toolMap = $derived(byPlacement((t) => t.outline));
  const holeMap = $derived(byPlacement((t) => t.finger_holes ?? []));
  /** One placement for each tool in the bin. */
  const firstOfEach = $derived(placements.filter((p) => p.tool_id === realId(p.tool_id)));
  // The list is this bin's tools, not the library: what is on the board or has been this
  // session. The rest wait behind Import.
  let kept = $state.raw(new Set<number>());
  $effect(() => {
    const ids = placements.map((p) => realId(p.tool_id));
    const have = untrack(() => kept);
    if (ids.some((id) => !have.has(id))) kept = new Set([...have, ...ids]);
  });
  const allRows = $derived(buildToolRows(tools, placements, tool?.id ?? null));
  const toolRows = $derived.by(() => {
    // another version of a placed tool is not a row of its own
    const placed = new Set(allRows.filter((r) => r.count > 0).map((r) => r.tool.family));
    return allRows.filter(
      (r) => r.count > 0 || ((r.active || kept.has(r.tool.id)) && !placed.has(r.tool.family)),
    );
  });
  const library = $derived.by(() => {
    const here = new Set(toolRows.map((r) => r.tool.family ?? r.tool.id));
    return latestVersions(tools.filter((t) => !t.trashed)).filter((t) => !here.has(t.family ?? t.id));
  });
  /** The drawer tool's versions, and how it lies on the plane, in degrees from -180 to 180. */
  const versions = $derived(tool ? versionsOf(tools, tool) : []);
  const lie = $derived.by(() => {
    const deg = placements.find((p) => p.tool_id === tool?.id)?.rotation_deg ?? 0;
    return Math.round((deg > 180 ? deg - 360 : deg) * 10) / 10;
  });

  /** Point this bin's copies of a tool at another of its versions. Versions of one trace differ
   *  by a turn of their frame, undone here so the shape stays where it lies. */
  async function useVersion(from: Tool, to: Tool) {
    if (from.id === to.id) return;
    const turn = from.trace_id === to.trace_id ? (from.frame_deg ?? 0) - (to.frame_deg ?? 0) : 0;
    const on = (id: number) => (realId(id) === from.id ? to.id + (id - from.id) : id);
    const placed = isToolInBin(placements, from.id);
    const next = placements.map((p) =>
      realId(p.tool_id) === from.id
        ? { ...p, tool_id: on(p.tool_id), rotation_deg: normaliseDegrees(p.rotation_deg + turn) }
        : p,
    );
    const rides = channels.map((c) => (c.pinned_to === from.id ? { ...c, pinned_to: to.id } : c));
    kept = new Set([...kept].map(on));
    switchActiveTool(to.id);
    if (placed) await setItems({ placements: next, channels: rides, labels }, false);
  }

  /** The right click's way to the drawer's Box controls, set to how the tool lies. */
  async function openBox(toolId: number) {
    switchActiveTool(toolId);
    drawerOpen = true;
    await tick();
    turnDeg = String(lie);
    const section = document.querySelector<HTMLDetailsElement>('[data-testid="sec-tool"]');
    if (section) section.open = true;
    const slider = section?.querySelector<HTMLInputElement>('#turn');
    slider?.scrollIntoView?.({ block: 'center' });
    slider?.focus();
  }

  /** The interior the plane draws and the clamps use: the API's last answered inset, or the
   *  margin the slider now names when that is larger (the wall/lip rule is the API's floor). */
  const insetMm = $derived(Math.max(parseInset(binResult?.inset) ?? 0, Number(margin) || 0));
  /** The interior the API clipped to (the keep-out drawn and the clip rect), when it reported one. */
  const interior = $derived(parseInterior(binResult?.interior ?? null));

  /** Post the board. `fit` omits the grid (the API sizes it and centres the group); `keep`
   *  names the grid so the placements are honoured exactly as sent. A user change is queued
   *  for the store; a board that was just loaded is not. */
  async function request(mode: 'fit' | 'keep', save = true, byHand = false) {
    if (placements.length === 0) return;
    if (mode === 'fit' && fixedSize && grid && !byHand) mode = 'keep';
    retryOp = null;
    if (save) ctx.dirty = true;
    const opts = options();
    if (!validateOptions(opts)) return;
    const mine = ++seq;
    const myCtx = ctx;
    generating = true;
    error = null;
    let run: Promise<boolean> | null = null;
    run = (async (): Promise<boolean> => {
      try {
        const asked = gridFor(mode, grid);
        const sent = placements;
        const [res, answer] = await Promise.all([
          layoutBin(asked, sent, opts),
          layoutRings(asked, sent, opts),
        ]);
        if (mine !== seq || !myCtx.live) {
          URL.revokeObjectURL(res.url);
          return false;
        }
        // a margin band too big for the grid cannot be moved inside it: grow the bin instead
        if (mode === 'keep' && save && !fixedSize && answer.pockets.some(tooBig(answer.interior))) {
          URL.revokeObjectURL(res.url);
          void request('fit', save);
          return false;
        }
        pocketRings = new Map(
          answer.pockets.map((r, i) => [
            sent[i].tool_id,
            {
              ring: r.outer.map(([x, y]) => ({ x, y })),
              margin: (r.margin ?? []).map(([x, y]) => ({ x, y })),
              at: { ...sent[i], ...answer.placements[i], tool_id: sent[i].tool_id },
            },
          ]),
        );
        // the API clamps a channel's centre into the wall keep-out: adopt where it cut
        if (answer.channels.length === channels.length) channels = answer.channels;
        const g = parseGrid(res.grid);
        if (g) grid = g;
        // a fixed bin does not grow, so say when something no longer fits it
        if (fixedSize && answer.pockets.some((r) => tooBig(answer.interior)({ margin: r.margin?.length ? r.margin : r.outer }))) {
          error = TOO_SMALL;
        }
        // adopt where the API actually cut: after a fit the group has been re-centred
        const answered = parsePlacements(res.placements);
        // the answer has positions and turns only: scale and group stay as they were
        if (answered && answered.length === placements.length)
          placements = answered.map((a, i) => ({ ...placements[i], ...a, tool_id: sent[i].tool_id }));
        if (destroyed) {
          URL.revokeObjectURL(res.url);
          return true;
        }
        if (binResult) URL.revokeObjectURL(binResult.url);
        binResult = res;
        if (save || !boardHistory) recordBoardState();
        if (save) queueSave();
        return true;
      } catch (e) {
        // tools turned or resized into each other may not separate in this grid: fit one
        const cramped = String(e).includes('cannot keep');
        if (mode === 'keep' && save && !fixedSize && mine === seq && cramped) {
          void request('fit', save);
          return false;
        }
        if (mine === seq && myCtx.live && !destroyed) {
          error = e instanceof Error ? e.message : String(e);
          if (fixedSize && cramped) {
            error = TOO_SMALL;
          }
          retryOp = () => {
            if (placements.length > 0) void request(mode, save);
          };
        }
        return false;
      } finally {
        if (run && inflightBuild === run) inflightBuild = null;
        if (mine === seq && !destroyed) generating = false;
      }
    })();
    if (save) inflightBuild = run;
    await run;
  }

  /** Whether a pocket's margin band is larger than the interior on either axis. */
  function tooBig([minX, minY, maxX, maxY]: [number, number, number, number]) {
    const inner = { minX: minX - 0.01, minY: minY - 0.01, maxX: maxX + 0.01, maxY: maxY + 0.01 };
    return ({ margin = [] }: { margin?: [number, number][] }) =>
      margin.length > 0 && !shiftInside(bounds(margin.map(([x, y]) => ({ x, y }))), inner).fits;
  }

  /** The board as an undoable snapshot, or null when there is nothing on it. */
  function boardState(): BoardState | null {
    if (!grid || placements.length === 0) return null;
    const opts = options();
    return {
      grid,
      placements,
      channels,
      labels,
      name: binName,
      holes: firstOfEach.map((p) => [p.tool_id, holeMap.get(p.tool_id) ?? []]),
      height_units: opts.height_units ?? 0,
      cutout_depth: opts.cutout_depth ?? 0,
      cutout_chamfer: opts.cutout_chamfer ?? 0,
      magnets: opts.magnets ?? true,
      stacking_lip: opts.stacking_lip ?? true,
      clearance: opts.clearance ?? 1,
      padding: opts.padding ?? 0,
      margin_mm: opts.margin_mm ?? 5,
    };
  }

  /** Record the settled board as one history entry (skip an unchanged board). */
  function recordBoardState() {
    const st = boardState();
    if (!st) return;
    if (!boardHistory) {
      boardHistory = startBoardHistory(st);
      return;
    }
    const cur = currentBoard(boardHistory);
    if (cur !== null && sameBoardState(cur, st)) return;
    boardHistory = recordBoard(boardHistory, st);
  }

  /** Put a history state back on the board and rebuild the bin for it (no new entry).
   *  A null state is a discarded board: the board is emptied and nothing is rebuilt. */
  async function applyBoard(st: BoardState | null) {
    if (st === null) {
      await discardBoard();
      return;
    }
    clearRebuildTimers();
    const myCtx = ctx;
    grid = st.grid;
    placements = st.placements;
    channels = st.channels;
    labels = st.labels ?? [];
    binName = st.name ?? '';
    const nextActive = activeForPlacements(st.placements, tool?.id ?? null);
    if (nextActive !== null && nextActive !== (tool?.id ?? null)) {
      switchActiveTool(nextActive);
    }
    for (const [id, held] of st.holes ?? []) {
      if (JSON.stringify(held) !== JSON.stringify(holeMap.get(id) ?? [])) {
        onupdated(await setFingerHoles(id, held));
        if (!myCtx.live || destroyed) return;
      }
    }
    heightUnits = String(st.height_units);
    cutoutDepth = String(st.cutout_depth);
    clearance = String(st.clearance);
    chamfer = String(st.cutout_chamfer);
    magnets = st.magnets;
    lip = st.stacking_lip;
    padding = String(st.padding);
    margin = String(st.margin_mm);
    fixedSize = !!st.fixed_size;
    collide = st.collide ?? true;
    queueSave();
    await request('keep', false);
  }

  let canUndoHistory = $derived(boardHistory !== null && canUndoBoard(boardHistory));
  let canRedoHistory = $derived(boardHistory !== null && canRedoBoard(boardHistory));

  /** Undo one board change. */
  async function undoBoardNow() {
    if (!boardHistory || planeBusy) return;
    const h = undoBoard(boardHistory);
    if (!h) return;
    historyBusy = true;
    try {
      boardHistory = h;
      await applyBoard(currentBoard(h));
    } finally {
      historyBusy = false;
    }
  }

  /** Redo one board change. */
  async function redoBoardNow() {
    if (!boardHistory || planeBusy) return;
    const h = redoBoard(boardHistory);
    if (!h) return;
    historyBusy = true;
    try {
      boardHistory = h;
      await applyBoard(currentBoard(h));
    } finally {
      historyBusy = false;
    }
  }

  /** Start a fresh history at the board as it is now (after a load or a discard). */
  function resetHistory() {
    const st = boardState();
    boardHistory = st ? startBoardHistory(st) : null;
  }

  /** The board as it would be stored, or null when there is nothing to store. The stored grid
   *  is the numbered one the answer reported, never the "fit" intent: a fit re-centres the
   *  group, so storing it would move a dragged tool on reload. */
  function snapshot(): BoardSnapshot | null {
    if (!grid || placements.length === 0) return null;
    const opts = options();
    if (optionsError(opts) !== null) return null;
    return {
      grid,
      placements,
      height_units: opts.height_units ?? 0,
      cutout_depth: opts.cutout_depth ?? 0,
      cutout_chamfer: opts.cutout_chamfer ?? 0,
      magnets: opts.magnets ?? true,
      stacking_lip: opts.stacking_lip ?? true,
      clearance: opts.clearance ?? 1,
      padding: opts.padding ?? 0,
      margin_mm: opts.margin_mm ?? 5,
      fixed_size: fixedSize,
      collide,
      channels,
      name: binName,
      labels,
    };
  }

  function resetOptionsToDefaults() {
    heightUnits = '4';
    cutoutDepth = '20';
    clearance = '1';
    chamfer = '0';
    padding = '0';
    margin = '5';
    magnets = true;
    lip = true;
    fixedSize = false;
    collide = true;
    channels = [];
    labels = [];
    binName = '';
  }

  function clearRebuildTimers(): boolean {
    let pending = false;
    if (nudgeTimer) {
      clearTimeout(nudgeTimer);
      nudgeTimer = null;
      pending = true;
    }
    if (marginTimer) {
      clearTimeout(marginTimer);
      marginTimer = null;
      pending = true;
    }
    return pending;
  }

  async function deleteStoredBin(id: number, queued = true) {
    try {
      await (queued ? queueBinWrite(() => deleteBin(id)) : deleteBin(id));
    } catch (e) {
      if (!destroyed) {
        error = e instanceof Error ? e.message : String(e);
        retryOp = () => {
          error = null;
          retryOp = null;
          void deleteStoredBin(id);
        };
      }
    }
  }

  /** Write the board: POST the first time, PUT after. A saved bin is identified only by id. */
  function saveNow(wait: Promise<boolean> | null = null): Promise<void> {
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    const myCtx = ctx;
    const activeId = tool?.id ?? activeForPlacements(placements, null);
    return queueBinWrite(async () => {
      if (wait && !(await wait)) return;
      const snap = snapshot();
      if (!myCtx.live || !snap) return;
      if (myCtx.lastSaved && sameBoard(snap, myCtx.lastSaved)) {
        if (!destroyed && myCtx.live && saveState === 'failed') saveState = 'saved';
        return;
      }
      if (!destroyed && myCtx.live) saveState = 'saving';
      try {
        const creating = myCtx.savedBinId === null;
        const body = binBody(snap);
        const row = creating
          ? await createBin(body)
          : await updateBin(myCtx.savedBinId as number, body);
        if (!myCtx.live) {
          if (creating) await deleteStoredBin(row.id, false);
          return;
        }
        myCtx.savedBinId = row.id;
        myCtx.lastSaved = snap;
        syncEntry(myCtx, activeId);
        if (!destroyed && myCtx.live) {
          saveState = 'saved';
        }
      } catch {
        if (!destroyed && myCtx.live) {
          saveState = 'failed';
        }
      }
    });
  }

  /** Store the board about 400 ms after the last change lands. */
  function queueSave() {
    ctx.dirty = true;
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(() => void saveNow(), 400);
  }

  /** Write any pending or in-flight edit and wait for every queued bin write to settle. */
  function flushSave(): Promise<void> {
    const pendingBuild = inflightBuild;
    const hadRebuild = clearRebuildTimers();
    if (pendingBuild || saveTimer || hadRebuild) return saveNow(pendingBuild);
    return flushBinWrites();
  }

  /** Show a stored bin: its grid, placements and options, and the mesh rebuilt from them. */
  function adopt(row: SavedBin) {
    const myCtx = nextCtx(false, row.id);
    binName = row.name;
    grid = { x: row.grid_x, y: row.grid_y };
    placements = withInstances(row.placements);
    const nextActive = activeForPlacements(placements, tool?.id ?? null);
    if (nextActive !== null && nextActive !== (tool?.id ?? null)) {
      switchActiveTool(nextActive);
    }
    heightUnits = String(row.height_units);
    cutoutDepth = String(row.cutout_depth);
    clearance = String(row.clearance);
    chamfer = String(row.cutout_chamfer);
    magnets = row.magnets;
    lip = row.stacking_lip;
    padding = String(row.padding ?? 0);
    margin = String(row.margin_mm ?? 5);
    fixedSize = !!row.fixed_size;
    collide = row.collide ?? true;
    channels = row.channels ?? [];
    labels = row.labels ?? [];
    saveState = 'idle';
    myCtx.lastSaved = snapshot();
    syncEntry(myCtx, nextActive ?? tool?.id ?? null);
    resetHistory();
    void request('keep', false);
  }

  let loadSeq = 0;
  let initialized = false;

  /** Open or resume the bin session once on mount; active-tool switches never come back here. */
  async function openEntry(entry: BinStart) {
    const myLoad = ++loadSeq;
    const prevDone = flushSave();
    seq += 1;
    inflightBuild = null;
    generating = false;
    loaded = false;
    error = null;
    retryOp = null;
    await prevDone;
    if (myLoad !== loadSeq || destroyed) return;
    // The previous mount's first save may have published its bin ID while we waited.
    entry = start ?? entry;

    nextCtx(entry.kind === 'traced' || entry.kind === 'new');
    resetOptionsToDefaults();
    saveState = 'idle';
    if (binResult && (entry.kind !== 'traced' || binResult !== entry.bin)) {
      URL.revokeObjectURL(binResult.url);
      binResult = null;
    }
    grid = null;
    placements = [];
    boardHistory = null;
    turnDeg = '0';
    turnNote = null;
    turnError = null;
    holesError = null;

    if (entry.kind === 'traced') {
      const myCtx = ctx;
      binResult = entry.bin;
      grid = parseGrid(entry.bin.grid);
      const t = tools.find((x) => x.id === entry.toolId) ?? tool;
      placements =
        t && t.outline.length >= 3
          ? [seedPlacement(t.id, grid, t.outline, parseInset(entry.bin.inset) ?? 0)]
          : [];
      loaded = true;
      syncEntry();
      if (grid && placements.length > 0) {
        resetHistory();
        await saveNow();
      } else if (placements.length > 0 && myCtx.live) {
        await request('fit', true);
      }
      return;
    }

    if (entry.kind === 'new') {
      placements = seedNewBinPlacements(entry.toolIds, toolMap, Number(margin) || 0);
      loaded = true;
      syncEntry();
      if (placements.length > 0) {
        await request('fit', true);
      }
      return;
    }

    try {
      const rows = await listBins(entry.kind === 'tool' ? entry.toolId : undefined);
      if (myLoad !== loadSeq || destroyed) return;
      if (entry.kind === 'saved') {
        const found = rows.find((r) => r.id === entry.binId);
        if (!found) {
          error = 'Saved bin not found';
          retryOp = () => void openEntry(entry);
          return;
        }
        loaded = true;
        adopt(found);
        return;
      }
      loaded = true;
      if (rows.length > 0) {
        adopt(rows[0]);
        return;
      }
      const t = tools.find((x) => x.id === entry.toolId) ?? tool;
      if (!t || t.outline.length < 3) return;
      placements = [seedPlacement(t.id, null, t.outline, Number(margin) || 0)];
      void request('keep', false);
    } catch (e) {
      if (myLoad !== loadSeq || destroyed) return;
      error = e instanceof Error ? e.message : String(e);
      retryOp = () => void openEntry(entry);
    }
  }

  // Leaving the view writes any pending or in-flight edit so the library and stops stay current.
  onDestroy(() => {
    destroyed = true;
    if (binResult) {
      URL.revokeObjectURL(binResult.url);
      binResult = null;
    }
    syncEntry();
    void flushSave();
  });

  $effect(() => {
    if (initialized || start === null) return;
    const entry =
      start ??
      (tool
        ? initialBin
          ? { kind: 'traced', toolId: tool.id, bin: initialBin }
          : { kind: 'tool', toolId: tool.id }
        : null);
    if (!entry) return;
    initialized = true;
    untrack(() => void openEntry(entry));
  });

  // Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y outside a text field step the board history.
  $effect(() => {
    const onkey = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.altKey) return;
      const el = event.target as HTMLElement | null;
      const tag = el?.tagName?.toLowerCase();
      if (tag === 'input' || tag === 'textarea' || tag === 'select' || el?.isContentEditable) return;
      const k = event.key.toLowerCase();
      if (k === 'z' && event.shiftKey) {
        event.preventDefault();
        void redoBoardNow();
      } else if (k === 'z') {
        event.preventDefault();
        void undoBoardNow();
      } else if (k === 'y') {
        event.preventDefault();
        void redoBoardNow();
      }
    };
    window.addEventListener('keydown', onkey);
    return () => window.removeEventListener('keydown', onkey);
  });

  // The plane's keys: V (back to selecting), C (add notch), G (snap), R, Del and ? (the key list). A text field
  // keeps its letters; Ctrl+Z and friends are the board history's.
  $effect(() => {
    const onkey = (event: KeyboardEvent) => {
      const el = event.target as HTMLElement | null;
      const tag = el?.tagName?.toLowerCase();
      if (tag === 'input' || tag === 'textarea' || tag === 'select' || el?.isContentEditable) return;
      if (event.key === 'Escape') {
        if (addMenu) addMenu = null;
        else plane?.select('none');
        return;
      }
      const hit = matchBinShortcut(event);
      if (!hit) return;
      event.preventDefault();
      if (hit === 'channel') {
        toggleAddMenu();
      } else if (hit === 'snap') {
        toggleSnap();
      } else if (hit === 'shortcuts') {
        pillHelp = !pillHelp;
      } else if (hit === 'selectAll') {
        plane?.select('all');
      } else if (hit === 'group' || hit === 'ungroup' || hit === 'reset' || hit === 'remove') {
        plane?.select(hit);
      } else if (hit === 'select') addMenu = null; // selecting is the plane's normal state
    };
    window.addEventListener('keydown', onkey);
    return () => window.removeEventListener('keydown', onkey);
  });

  const box = $derived(tool && tool.outline.length > 0 ? outlineBox(tool.outline) : null);

  function options(): BinOptions {
    return {
      height_units: Number(heightUnits),
      cutout_depth: Number(cutoutDepth),
      clearance: Number(clearance),
      cutout_chamfer: Number(chamfer),
      padding: Number(padding),
      margin_mm: Number(margin),
      magnets,
      stacking_lip: lip,
      fixed_size: fixedSize,
      collide,
      channels,
      labels,
    };
  }

  function optionsError(opts: BinOptions): string | null {
    if (!Number.isFinite(opts.height_units) || (opts.height_units ?? 0) < HEIGHT_UNITS_RANGE.min) {
      return `height units must be ${HEIGHT_UNITS_RANGE.min} or more`;
    }
    if (!Number.isFinite(opts.cutout_depth) || (opts.cutout_depth ?? 0) <= 0) {
      return 'cutout depth must be a positive number';
    }
    if (!Number.isFinite(opts.cutout_chamfer) || (opts.cutout_chamfer ?? 0) < 0) {
      return 'chamfer must be a number, 0 or more';
    }
    if (!Number.isFinite(opts.clearance) || (opts.clearance ?? 0) < 0) {
      return 'clearance must be zero or more';
    }
    if (!Number.isFinite(opts.margin_mm) || (opts.margin_mm ?? 0) < 0) {
      return 'margin must be zero or more';
    }
    return null;
  }

  function validateOptions(opts: BinOptions): boolean {
    const msg = optionsError(opts);
    if (msg) error = msg;
    return msg === null;
  }

  /** Turn the stored outline by the field's degrees and rebuild the bin around it. */
  async function turnOutline() {
    if (planeBusy || !tool) return;
    const targetId = tool.id;
    const myCtx = ctx;
    const deg = Number(turnDeg);
    if (!Number.isFinite(deg)) {
      turnError = 'the turn must be a number of degrees';
      return;
    }
    turnBusy = true;
    try {
      const from = tool;
      const updated = await turnTool(targetId, deg);
      onupdated(updated);
      if (destroyed || !myCtx.live) return;
      turnDeg = '0';
      turnNote = null;
      turnError = null;
      await useVersion(from, updated);
    } catch (e) {
      if (!destroyed && myCtx.live) {
        turnError = e instanceof Error ? e.message : String(e);
      }
    } finally {
      turnBusy = false;
    }
  }

  /** Straighten the stored outline: the API turns its long axis plumb and says by how much. */
  async function straightenOutline() {
    if (planeBusy || !tool) return;
    const targetId = tool.id;
    const myCtx = ctx;
    turnBusy = true;
    try {
      const from = tool;
      const res = await straightenTool(targetId);
      onupdated(res.tool);
      if (destroyed || !myCtx.live) return;
      await useVersion(from, res.tool);
      turnNote = alignedNote(res.turned_deg);
      turnError = null;
    } catch (e) {
      if (!destroyed && myCtx.live) {
        turnError = e instanceof Error ? e.message : String(e);
      }
    } finally {
      turnBusy = false;
    }
  }

  /** Post the tool's finger holes, then rebuild the board so the bin shows the notch. */
  async function saveHoles(next: Cut[], toolId = tool?.id) {
    if (planeBusy || toolId === undefined) return;
    const targetId = toolId;
    const myCtx = ctx;
    holesBusy = true;
    holesError = null;
    try {
      const updated = await setFingerHoles(targetId, next);
      onupdated(updated);
      if (destroyed || !myCtx.live) return;
      if (isToolInBin(placements, targetId)) await request('keep');
    } catch (e) {
      if (!destroyed && myCtx.live) {
        holesError = e instanceof Error ? e.message : String(e);
      }
    } finally {
      holesBusy = false;
    }
  }

  function saveHoleList(next: Cut[], onBin: boolean) {
    if (planeBusy) return;
    holesError = null;
    if (onBin) void moveChannel(next);
    else void saveHoles(next);
  }

  function editHole(i: number, onBin: boolean, next: Cut) {
    const list = onBin ? channels : holes;
    saveHoleList(list.map((cut, k) => k === i ? next : cut), onBin);
  }

  function setHoleNumber(
    i: number,
    onBin: boolean,
    cut: Cut,
    key: keyof Omit<Cut, 'shape'>,
    value: string,
  ) {
    const optional = key === 'depth_override';
    const positive = optional || key === 'radius' || key === 'width' || key === 'height';
    const v = value.trim() === '' ? null : Number(value);
    if ((v === null && !optional) || (v !== null && (!Number.isFinite(v) || (positive && v <= 0)))) {
      holesError = positive ? 'Enter a positive number.' : 'Enter a number.';
      return;
    }
    editHole(i, onBin, { ...cut, [key]: v });
  }

  /** A drag keeps the grid; a turn can need a wider one, so it fits (see modeFor). */
  async function place(next: Placement) {
    clearRebuildTimers();
    const prev = placements.find((p) => p.tool_id === next.tool_id);
    if (prev) channels = carryPinnedChannels(channels, next.tool_id, prev, next);
    placements = upsertPlacement(placements, next);
    await request(prev ? modeFor(prev, next) : 'keep');
  }

  /** An arrow nudge moves the board at once; the request lands once the burst settles. */
  function nudge(next: Placement) {
    ctx.dirty = true;
    const prev = placements.find((p) => p.tool_id === next.tool_id);
    if (prev) channels = carryPinnedChannels(channels, next.tool_id, prev, next);
    placements = upsertPlacement(placements, next);
    if (nudgeTimer) clearTimeout(nudgeTimer);
    nudgeTimer = setTimeout(() => {
      nudgeTimer = null;
      void request('keep');
    }, 300);
  }

  /** Switch which tool the per-tool drawer settings show, without reloading the board. */
  function switchActiveTool(id: number) {
    if (tool?.id === id) return;
    turnDeg = '0';
    turnNote = null;
    turnError = null;
    holesError = null;
    onselect?.(id);
    syncEntry(ctx, id);
  }

  /** Add a tool (checkbox tick or row click) or activate an already-placed row. */
  async function addPlaced(toolId: number, activate: boolean) {
    if (!loaded || (!isToolInBin(placements, toolId) && generating)) return;
    const change = addToolToBoard(
      placements,
      toolId,
      tool?.id ?? null,
      toolMap,
      grid,
      insetMm,
      activate,
    );
    if (change.kind === 'noop') return;
    switchActiveTool(change.activeId);
    if (change.kind === 'fit') {
      clearRebuildTimers();
      ctx.dirty = true;
      placements = change.placements;
      syncEntry(ctx, change.activeId);
      await request('fit');
    }
  }

  /** The drawer's − number +: how many copies of a tool this bin holds. */
  async function setCount(toolId: number, count: number) {
    if (!loaded || generating || !Number.isInteger(count) || count < 0) return;
    const wanted = Math.min(count, 20);
    const next = withCount(placements, toolId, wanted, toolMap, grid, insetMm);
    if (next.length === placements.length) return;
    // a channel pinned to a tool that leaves the bin is freed, not deleted
    const freed = channels.map((c) =>
      c.pinned_to === toolId && wanted === 0 ? { ...c, pinned_to: null } : c,
    );
    if (next.length > 0) switchActiveTool(wanted > 0 ? toolId : (activeForPlacements(next, null) as number));
    await setItems({ placements: next, channels: freed, labels }, true);
  }

  /** Bring library tools into this bin, one copy each, with one rebuild. */
  async function importTools(ids: number[]) {
    if (!loaded || generating || ids.length === 0) return;
    let next = placements;
    for (const id of ids) next = withCount(next, id, 1, toolMap, grid, insetMm);
    switchActiveTool(ids[ids.length - 1]);
    await setItems({ placements: next, channels, labels }, true);
  }

  /** Empty the board and delete its stored row by id (also what a redo of a discard does). */
  async function discardBoard(activeId = tool?.id ?? null) {
    clearRebuildTimers();
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    seq += 1;
    inflightBuild = null;
    generating = false;
    const id = ctx.savedBinId;
    nextCtx(true);
    binName = '';
    saveState = 'idle';
    if (binResult) URL.revokeObjectURL(binResult.url);
    binResult = null;
    placements = [];
    channels = [];
    labels = [];
    grid = null;
    error = null;
    retryOp = null;
    syncEntry(ctx, activeId);
    if (id !== null) {
      await deleteStoredBin(id);
    }
  }

  async function fit() {
    clearRebuildTimers();
    await request('fit', true, true);
  }

  function setFixed(on: boolean) {
    fixedSize = on;
    if (!on) return void request('fit');
    recordBoardState();
    queueSave();
  }

  /** Add a label at the bin's centre and rebuild the board. */
  function addLabel(at?: Point) {
    const g = grid;
    const x = at?.x ?? (g ? (g.x * 42) / 2 : 21);
    const y = at?.y ?? (g ? (g.y * 42) / 2 : 21);
    labels = [
      ...labels,
      {
        text: 'Label',
        x_mm: x,
        y_mm: y,
        rotation_deg: 0,
        size_mm: 6,
        depth_mm: 0.6,
        family: 'sans',
        mode: 'raised',
      },
    ];
    void request('keep');
  }

  function setLabel(i: number, patch: Partial<Label>) {
    labels = labels.map((l, k) => (k === i ? { ...l, ...patch } : l));
    rebuild();
  }

  function removeLabel(i: number) {
    labels = labels.filter((_, k) => k !== i);
    void request('keep');
  }

  async function setLabels(next: Label[]) {
    labels = next;
    await request('keep');
  }

  /** A group move, turn, resize or (un)grouping from the plane: one rebuild, one undo step.
   *  `refit` grows the grid when the selection no longer fits it. */
  async function setItems(next: PlaneItems, refit: boolean) {
    clearRebuildTimers();
    const resized = next.placements.length !== placements.length;
    if (resized && next.placements.length === 0) {
      if (boardHistory !== null) boardHistory = recordDiscard(boardHistory);
      await discardBoard();
      return;
    }
    ({ placements, channels, labels } = next);
    if (resized) {
      placements = withInstances(placements);
      const active = activeForPlacements(placements, tool?.id ?? null);
      if (active !== null && active !== tool?.id) switchActiveTool(active);
      ctx.dirty = true;
      syncEntry(ctx, active);
    }
    await request(refit ? 'fit' : 'keep');
  }


  /** G: snap off, or back to the step it last held. */
  function toggleSnap() {
    if (snapStep === 0) {
      snapStep = lastSnap;
    } else {
      lastSnap = snapStep;
      snapStep = 0;
    }
  }

  // The step G restores is the last one the pill's select held.
  $effect(() => {
    if (snapStep !== 0) lastSnap = snapStep;
  });

  /** The margin slider: the limit moves at once (every placed tool and channel is pulled
   *  inside it). */
  function setMargin(v: string) {
    margin = v;
    const m = Number(v);
    if (grid && Number.isFinite(m) && m >= 0) {
      const inset = Math.max(parseInset(binResult?.inset) ?? 0, m);
      placements = placements.map((p) =>
        clampPlacement(p, grid as Grid, toolMap.get(p.tool_id) ?? [], inset),
      );
      channels = channels.map((c) => clampChannelCentre(c, grid as Grid, inset));
    }
    rebuild();
  }

  /** A setting rebuilds the bin once it settles, so the download is what is on screen. */
  function rebuild() {
    if (!loaded) return;
    ctx.dirty = true;
    if (marginTimer) clearTimeout(marginTimer);
    marginTimer = setTimeout(() => {
      marginTimer = null;
      void request('keep');
    }, 300);
  }

  /** The size of a fixed bin, typed in grid cells. */
  async function setGrid(axis: 'x' | 'y', cells: number) {
    if (!grid || !Number.isInteger(cells) || cells < 1) return;
    fixedSize = true;
    grid = { ...grid, [axis]: cells };
    setMargin(margin);
  }

  /** Persist the next list of bin-level finger holes. */
  async function moveChannel(next: Cut[]) {
    channels = next;
    await request('keep');
  }

  const retryBuild = $derived(!marginTimer && !nudgeTimer && retryOp !== null);
  const retrySave = $derived(!marginTimer && !nudgeTimer && !error && saveState === 'failed');

  const clearanceMm = $derived(Number(clearance));
  /** The cutout depth slider: the API's 5 mm floor to the ceiling its last answer reported. */
  const depthRange = $derived(depthSlider(parseMaxDepth(binResult?.maxDepth ?? null)));
  /** What the margin takes from each side, as the plane draws it: the API's answer, else ours. */
  const sideMm = $derived(interior?.minX ?? insetMm);
  /** The grid's size as the chosen view states it: the whole bin, or what is usable inside. */
  const gridSize = $derived.by(() => {
    if (!grid) return null;
    const cut = bounded ? 2 * sideMm : 0;
    const size = [grid.x, grid.y].map((n) => +(n * GRID_PITCH_MM - cut).toFixed(1)).join(' × ');
    return bounded ? `${size} mm usable inside the margin` : `${size} mm outside`;
  });
</script>

{#snippet holeRows(list: Cut[], prefix: 'channel' | 'hole')}
  {#if list.length === 0}
    <p class="muted small">No notches yet</p>
  {/if}
  {#each list as h, i (i)}
    <div class="hole-row" data-testid={`${prefix}-row`}>
      <div class="field shape">
        <label for={`${prefix}-shape-${i}`}>Shape</label>
        <select
          id={`${prefix}-shape-${i}`}
          class="hole-shape"
          aria-label="Notch shape"
          data-testid={`${prefix}-shape-select`}
          disabled={planeBusy}
          value={h.shape}
          onchange={(e) => editHole(i, prefix === 'channel', cutWithShape(h, e.currentTarget.value))}
        >
          {#each HOLE_SHAPES as s (s)}
            <option value={s}>{shapeLabel(s)}</option>
          {/each}
        </select>
      </div>
      {#if sizedByRadius(h.shape)}
        <div class="field">
          <label for={`${prefix}-radius-${i}`}>Radius (mm)</label>
          <input
            id={`${prefix}-radius-${i}`}
            value={h.radius}
            inputmode="decimal"
            disabled={planeBusy}
            data-testid={`${prefix}-radius`}
            onchange={(e) => setHoleNumber(i, prefix === 'channel', h, 'radius', e.currentTarget.value)}
          />
        </div>
      {:else}
        <div class="field">
          <label for={`${prefix}-width-${i}`}>Width (mm)</label>
          <input
            id={`${prefix}-width-${i}`}
            value={cutWidth(h)}
            inputmode="decimal"
            disabled={planeBusy}
            data-testid={`${prefix}-width`}
            onchange={(e) => setHoleNumber(i, prefix === 'channel', h, 'width', e.currentTarget.value)}
          />
        </div>
        <div class="field">
          <label for={`${prefix}-height-${i}`}>Height (mm)</label>
          <input
            id={`${prefix}-height-${i}`}
            value={cutHeight(h)}
            inputmode="decimal"
            disabled={planeBusy}
            data-testid={`${prefix}-height`}
            onchange={(e) => setHoleNumber(i, prefix === 'channel', h, 'height', e.currentTarget.value)}
          />
        </div>
      {/if}
      <div class="field">
        <label for={`${prefix}-depth-${i}`}>Depth (mm)</label>
        <input
          id={`${prefix}-depth-${i}`}
          value={h.depth_override ?? ''}
          placeholder={prefix === 'channel' ? 'bin' : 'pocket'}
          inputmode="decimal"
          disabled={planeBusy}
          data-testid={`${prefix}-depth`}
          onchange={(e) => setHoleNumber(i, prefix === 'channel', h, 'depth_override', e.currentTarget.value)}
        />
      </div>
      {#if prefix === 'channel'}
        <div class="field">
          <label for={`channel-pin-${i}`}>Pinned to</label>
          <select
            id={`channel-pin-${i}`}
            class="channel-pin"
            data-testid="channel-pin"
            disabled={planeBusy}
            value={h.pinned_to ?? ''}
            onchange={(e) =>
              editHole(i, true, { ...h, pinned_to: Number(e.currentTarget.value) || null })}
          >
            <option value="">nothing</option>
            {#each firstOfEach as p (p.tool_id)}
              <option value={p.tool_id}>{tools.find((t) => t.id === p.tool_id)?.name ?? `tool ${p.tool_id}`}</option>
            {/each}
          </select>
        </div>
      {/if}
      {#if prefix === 'hole'}
        <details class="adv">
          <summary class="advanced">Advanced</summary>
          <div class="fields">
            {#each HOLE_PLACE as [key, label] (key)}
              {#if key !== 'corner_radius' || h.shape === 'rounded_square'}
                <div class="field">
                  <label for={`hole-${key}-${i}`}>{label}</label>
                  <input
                    id={`hole-${key}-${i}`}
                    value={key === 'corner_radius' ? cutCornerRadius(h) : h[key]}
                    inputmode="decimal"
                    data-testid={`hole-${key}`}
                    disabled={planeBusy}
                    onchange={(e) => setHoleNumber(i, false, h, key, e.currentTarget.value)}
                  />
                </div>
              {/if}
            {/each}
          </div>
        </details>
      {/if}
      <button
        type="button"
        class="ghost"
        disabled={planeBusy}
        data-testid={`${prefix}-remove`}
        title="Remove this notch"
        onclick={() => saveHoleList(list.filter((_, k) => k !== i), prefix === 'channel')}
      >Remove</button>
    </div>
  {/each}
  {#if list.length > 0}
    <div class="hole-actions">
      <button
        type="button"
        class="ghost"
        disabled={planeBusy}
        data-testid={prefix === 'channel' ? 'clear-channels' : 'clear-holes'}
        onclick={() => saveHoleList([], prefix === 'channel')}
      >Clear notches</button>
    </div>
  {/if}
{/snippet}

<svelte:window onpointerdown={dismissAddMenu} />

<section class="binview">
  {#if !tool}
    <p class="muted">Trace an outline first, or pick a stored tool from the library.</p>
  {:else}
    <div class={drawerOpen ? 'layout' : 'layout collapsed'}>
      <aside class="drawer" data-testid="drawer" aria-label="Bin settings">
        <div class="drawer-head">
          {#if drawerOpen}
            <span class="drawer-title">Bin settings</span>
          {/if}
          <button
            type="button"
            class="drawer-toggle"
            onclick={() => (drawerOpen = !drawerOpen)}
            aria-expanded={drawerOpen}
            title={drawerOpen ? 'Collapse the settings' : 'Expand the settings'}
            data-testid="drawer-toggle"
          >
            {drawerOpen ? '◀' : '▶'}
          </button>
        </div>

        {#if drawerOpen}
          <div class="drawer-body">
            <fieldset class="drawer-fields" disabled={!loaded}>
              <section class="tools-group" data-testid="tool-list">
                <h4>Tools</h4>
                <ul>
                  {#each toolRows as row (row.tool.id)}
                    <li
                      class="tool-item {row.placed ? 'placed' : ''} {row.active ? 'active' : ''}"
                      data-testid="tool-item-{row.tool.id}"
                    >
                      <button
                        type="button"
                        class="tool-select {row.active ? 'active' : ''}"
                        disabled={!loaded || (!row.placed && generating)}
                        aria-current={row.active ? 'true' : undefined}
                        onclick={() => void addPlaced(row.tool.id, true)}
                        data-testid="tool-row"
                      >
                        <span class="tool-thumb" data-testid="tool-thumb">
                          <ToolThumb points={row.tool.outline} strokePx={1.1} />
                        </span>
                        <span class="tool-name">{row.tool.name}</span>
                        {#if row.tool.trashed}
                          <span class="tool-meta" title="It stays in this bin until you remove it">
                            {row.tool.purged ? 'deleted' : 'in trash'}
                          </span>
                        {:else if row.tool.thickness_mm !== null}
                          <span class="tool-meta">{row.tool.thickness_mm} mm</span>
                        {/if}
                      </button>
                      <div class="tool-count" data-testid="tool-count-{row.tool.id}">
                        <button
                          type="button"
                          aria-label="Remove one {row.tool.name}"
                          disabled={!loaded || generating || row.count === 0}
                          onclick={() => void setCount(row.tool.id, row.count - 1)}>−</button
                        >
                        <input
                          type="number"
                          min="0"
                          max="20"
                          aria-label="How many {row.tool.name} in this bin"
                          disabled={!loaded || generating}
                          value={row.count}
                          onchange={(e) => void setCount(row.tool.id, Number(e.currentTarget.value))}
                        />
                        <button
                          type="button"
                          aria-label="Add one {row.tool.name}"
                          disabled={!loaded || generating || row.count >= 20}
                          onclick={() => void setCount(row.tool.id, row.count + 1)}>+</button
                        >
                      </div>
                    </li>
                  {:else}
                    <li class="muted small">No tools in this bin yet.</li>
                  {/each}
                </ul>
                {#if library.length > 0}
                  <ImportTools
                    tools={library}
                    disabled={!loaded || generating}
                    onimport={(ids) => void importTools(ids)}
                  />
                {/if}
              </section>

              <details class="sec" open data-testid="sec-dimensions">
                <summary>
                  <span class="sec-name">Dimensions</span>
                  <span class="sec-val" data-testid="summary-dimensions">
                    {dimensionsSummary(Number(heightUnits), grid, true, Number(margin), bounded ? sideMm : null)}
                  </span>
                </summary>
                <div class="sec-body">
                  <div class="fields">
                    <SliderField
                      id="height-units"
                      label="Height units"
                      help={PARAM_HINTS.height_units}
                      unit="u"
                      value={heightUnits}
                      range={HEIGHT_UNITS_RANGE}
                      testid="height-units"
                      oninput={(v) => ((heightUnits = v), rebuild())}
                    />
                  </div>
                  <p class="readout" data-testid="grid-readout">
                    {#if grid}
                      {grid.x}×{grid.y} grid · {gridSize}
                    {:else}
                      grid fits automatically
                    {/if}
                  </p>
                  <div class="fields size-fields">
                    <div class="field">
                      <label for="bin-size">Bin size</label>
                      <select
                        id="bin-size"
                        value={fixedSize ? 'fixed' : 'auto'}
                        data-testid="bin-size"
                        onchange={(e) => setFixed(e.currentTarget.value === 'fixed')}
                      >
                        <option value="auto">Resizes to fit</option>
                        <option value="fixed">Fixed</option>
                      </select>
                    </div>
                    <!-- always there to type in: a typed size fixes the bin at it -->
                    {#if grid}
                      {#each ['x', 'y'] as const as axis (axis)}
                        <div class="field">
                          <label for="grid-{axis}">Grid {axis === 'x' ? 'width' : 'length'} (cells)</label>
                          <input
                            id="grid-{axis}"
                            type="number"
                            min="1"
                            step="1"
                            value={grid[axis]}
                            data-testid="grid-{axis}"
                            onchange={(e) => setGrid(axis, Number(e.currentTarget.value))}
                          />
                        </div>
                      {/each}
                    {/if}
                  </div>
                  <details class="adv">
                    <summary class="advanced">Advanced</summary>
                    <div class="fields">
                      <SliderField
                        id="margin"
                        label="Outer margin"
                        help={PARAM_HINTS.margin}
                        unit="mm"
                        value={margin}
                        range={MARGIN_RANGE}
                        testid="margin"
                        oninput={(v) => setMargin(v)}
                      />
                    </div>
                  </details>
                </div>
              </details>

              <details class="sec" open data-testid="sec-cutout">
                <summary>
                  <span class="sec-name">Cutout</span>
                  <span class="sec-val" data-testid="summary-cutout">
                    {cutoutSummary(Number(cutoutDepth), clearanceMm, Number(chamfer), Number(padding))}
                  </span>
                </summary>
                <div class="sec-body">
                  {#if tool.thickness_mm !== null}
                    <p class="muted small">{tool.name}'s {tool.thickness_mm} mm thickness sets its pocket depth.</p>
                  {/if}
                  <div class="fields">
                    <SliderField
                      id="cutout-depth"
                      label="Cutout depth"
                      help={PARAM_HINTS.cutout_depth}
                      unit="mm"
                      value={cutoutDepth}
                      range={depthRange}
                      testid="cutout-depth"
                      oninput={(v) => ((cutoutDepth = v), rebuild())}
                    />
                    <SliderField
                      id="clearance"
                      label="Clearance"
                      help={PARAM_HINTS.clearance}
                      unit="mm"
                      value={clearance}
                      range={CLEARANCE_RANGE}
                      testid="clearance"
                      oninput={(v) => ((clearance = v), rebuild())}
                    />
                  </div>
                  <details class="adv">
                    <summary class="advanced">Advanced</summary>
                    <div class="fields">
                      <SliderField
                        id="chamfer"
                        label="Top chamfer"
                        help={PARAM_HINTS.chamfer}
                        unit="mm"
                        value={chamfer}
                        range={CHAMFER_RANGE}
                        testid="chamfer"
                        oninput={(v) => ((chamfer = v), rebuild())}
                      />
                      <SliderField
                        id="tool-margin"
                        label="Tool margin"
                        help={PARAM_HINTS.tool_margin}
                        unit="mm"
                        value={padding}
                        range={PADDING_RANGE}
                        testid="tool-margin"
                        oninput={(v) => ((padding = v), rebuild())}
                      />
                    </div>
                  </details>
                </div>
              </details>

              <details class="sec" open data-testid="sec-base">
                <summary>
                  <span class="sec-name">Base</span>
                  <span class="sec-val" data-testid="summary-base">
                    {baseSummary(lip, magnets)}
                  </span>
                </summary>
                <div class="sec-body">
                  <div class="fields">
                    <div class="switch-field">
                      <label class="switch">
                        <input
                          type="checkbox"
                          role="switch"
                          aria-checked={lip}
                          bind:checked={lip}
                          onchange={rebuild}
                          data-testid="stacking-lip"
                        />
                        <span class="switch-track" aria-hidden="true"></span>
                        <span class="switch-text">Stacking lip</span>
                      </label>
                      <HelpTip label="Stacking lip" text={PARAM_HINTS.lip} />
                    </div>
                    <div class="switch-field">
                      <label class="switch">
                        <input
                          type="checkbox"
                          role="switch"
                          aria-checked={magnets}
                          bind:checked={magnets}
                          onchange={rebuild}
                          data-testid="magnets"
                        />
                        <span class="switch-track" aria-hidden="true"></span>
                        <span class="switch-text">Magnets</span>
                      </label>
                      <HelpTip label="Magnets" text={PARAM_HINTS.magnets} />
                    </div>
                  </div>
                </div>
              </details>

              <details class="sec" open data-testid="sec-board">
                <summary>
                  <span class="sec-name">Board</span>
                  <span class="sec-val" data-testid="summary-board">
                    {boardSummary(placements.length, snapStep, saveState)}
                  </span>
                </summary>
                <div class="sec-body" data-testid="board-bar">
                  <div class="btn-row">
                  <span class="placed-count muted">
                    {placements.length} {placements.length === 1 ? 'tool' : 'tools'} on the board
                    {#if saveState === 'saving'}
                      · saving…
                    {:else if saveState === 'saved'}
                      · saved
                    {:else if saveState === 'failed'}
                      · not saved
                    {/if}
                  </span>
                  {#if placements.length > 0}
                    <button type="button" onclick={fit} disabled={generating} data-testid="fit-grid" title="Fit the grid to the placed tools">
                      Fit grid
                    </button>
                  {/if}
                  <button
                    type="button"
                    class="ghost"
                    onclick={undoBoardNow}
                    disabled={!canUndoHistory || planeBusy}
                    data-testid="bin-undo"
                    title="Undo the last board change (Ctrl+Z)"
                  >Undo</button>
                  <button
                    type="button"
                    class="ghost"
                    onclick={redoBoardNow}
                    disabled={!canRedoHistory || planeBusy}
                    data-testid="bin-redo"
                    title="Redo the last undone change (Ctrl+Shift+Z)"
                  >Redo</button>
                  </div>

                  {#if placements.length > 0}
                    <div class="field">
                      <label for="bin-name">Bin name</label>
                      <input
                        id="bin-name"
                        value={binName}
                        placeholder="named after its tools"
                        data-testid="bin-name"
                        onchange={(e) => {
                          binName = e.currentTarget.value.trim();
                          recordBoardState();
                          queueSave();
                        }}
                      />
                    </div>
                  {/if}

                  <h5>Notches on the bin</h5>
                  {@render holeRows(channels, 'channel')}
                </div>
              </details>

              <details class="sec" open data-testid="sec-labels">
                <summary>
                  <span class="sec-name">Labels</span>
                  <span class="sec-val">{labels.length}</span>
                </summary>
                <div class="sec-body" data-testid="labels-group">
                {#each labels as l, i (i)}
                  <div class="label-row" data-testid={`label-row-${i}`}>
                    <input
                      type="text"
                      data-testid="label-text"
                      placeholder="Text"
                      value={l.text}
                      oninput={(e) => setLabel(i, { text: e.currentTarget.value })}
                    />
                    <select
                      data-testid="label-family"
                      value={l.family}
                      onchange={(e) => setLabel(i, { family: e.currentTarget.value as Label['family'] })}
                    >
                      <option value="sans">Sans</option>
                      <option value="serif">Serif</option>
                    </select>
                    <select
                      data-testid="label-mode"
                      value={l.mode}
                      onchange={(e) => setLabel(i, { mode: e.currentTarget.value as Label['mode'] })}
                    >
                      <option value="raised">Raised</option>
                      <option value="engraved">Engraved</option>
                    </select>
                    <input
                      type="number"
                      data-testid="label-size"
                      value={l.size_mm}
                      step="0.5"
                      min="1"
                      max="40"
                      oninput={(e) => setLabel(i, { size_mm: Number(e.currentTarget.value) })}
                    />
                    <input
                      type="number"
                      data-testid="label-depth"
                      value={l.depth_mm}
                      step="0.1"
                      min="0.2"
                      max="5"
                      oninput={(e) => setLabel(i, { depth_mm: Number(e.currentTarget.value) })}
                    />
                    <input
                      type="number"
                      data-testid="label-rotation"
                      value={l.rotation_deg}
                      step="15"
                      oninput={(e) => setLabel(i, { rotation_deg: Number(e.currentTarget.value) })}
                    />
                    <button type="button" data-testid="label-remove" onclick={() => removeLabel(i)}>×</button>
                  </div>
                {/each}
                <button type="button" data-testid="label-add" onclick={() => addLabel()}>Add label</button>
                </div>
              </details>

              <details class="sec" open data-testid="sec-tool">
                <summary>
                  <span class="sec-name">Tool</span>
                  <span class="sec-val" data-testid="summary-tool">
                    {toolSummary(tool)}
                  </span>
                </summary>
                <div class="sec-body">
                  <h5>Notches on the tool</h5>
                  {@render holeRows(holes, 'hole')}

                  {#if versions.length > 1}
                    <label for="tool-version">Version in this bin</label>
                    <select
                      id="tool-version"
                      data-testid="tool-version"
                      value={tool.id}
                      disabled={planeBusy}
                      onchange={(e) => {
                        const to = versions.find((v) => v.id === Number(e.currentTarget.value));
                        if (tool && to) void useVersion(tool, to);
                      }}
                    >
                      {#each versions as v (v.id)}
                        <option value={v.id}>v{v.version}{v === versions.at(-1) ? ' (latest)' : ''}</option>
                      {/each}
                    </select>
                  {/if}

                  <h5 title="How the tool sits inside its box">Box</h5>
                  <div class="box-preview">
                    <ToolThumb
                      boxed
                      points={placedPoints(tool.outline, {
                        tool_id: 0,
                        x_mm: 0,
                        y_mm: 0,
                        rotation_deg: Number(turnDeg) || 0,
                      })}
                    />
                  </div>
                  <div class="fields">
                    <SliderField
                      id="turn"
                      label="Turn in box"
                      help={PARAM_HINTS.turn}
                      unit="°"
                      value={turnDeg}
                      range={TURN_RANGE}
                      testid="turn"
                      oninput={(v) => (turnDeg = v)}
                    />
                  </div>
                  <button type="button" data-testid="box-lie" onclick={() => (turnDeg = String(lie))}>
                    As it lies
                  </button>
                  <button
                    type="button"
                    onclick={turnOutline}
                    disabled={planeBusy}
                    data-testid="apply-turn"
                    title="Save the box above as a new version; the tool stays where it lies"
                  >
                    {turnBusy ? 'Saving…' : 'Save box'}
                  </button>
                  <button
                    type="button"
                    onclick={straightenOutline}
                    disabled={planeBusy}
                    data-testid="straighten"
                    title="Square the box to the tool's long axis"
                  >
                    Straighten
                  </button>
                  {#if turnNote}
                    <p class="muted small" data-testid="turn-note">{turnNote}</p>
                  {/if}
                  {#if turnError}
                    <p class="error" role="alert" data-testid="turn-error">{turnError}</p>
                  {/if}

                  <h5 title="The tool's thickness along its axis, in millimetres">Thickness profile</h5>
                  <p class="muted small" data-testid="profile-note">
                    {profileSummary(tool.stations, tool.profile_step_mm ?? null)}
                  </p>
                  {#if tool.outline.length > 0}
                    {#key tool.id}
                      <ProfileEditor
                        {tool}
                        onsaved={(t) => {
                          onupdated(t);
                          rebuild();
                        }}
                      />
                    {/key}
                  {/if}
                </div>
              </details>
            </fieldset>

            {#if error}
              <p class="error" role="alert">{error}</p>
            {/if}
            {#if retryBuild || retrySave}
              <button
                type="button"
                class="ghost"
                onclick={() => (retryBuild ? retryOp?.() : void saveNow())}
                disabled={generating}
                data-testid={retryBuild ? 'retry-bin' : 'retry-save'}
              >{retryBuild ? 'Retry' : 'Retry save'}</button>
            {/if}
          </div>
        {/if}
      </aside>

      <div class="workspace">
        <div class="ws-head">
          <p class="muted tool-line">
            {tool.name}
            · measured thickness: {tool.thickness_mm === null ? 'not set' : `${tool.thickness_mm} mm`}
            {#if box}
              · outline {box.width.toFixed(1)} × {box.height.toFixed(1)} mm · {tool.outline.length} points
            {:else}
              · no outline yet
            {/if}
          </p>
          {#if binResult}
            <p class="info" data-testid="bin-info">
              {formatBinInfo(binResult.volume, binResult.triangles, binResult.grid)}
              {#if !binResult.watertight}· not watertight{/if}
            </p>
            <a href={binResult.url} download="bin.stl" data-testid="download-stl">Download STL</a>
          {/if}
          {#if holesError}
            <p class="error" role="alert" data-testid="holes-error">{holesError}</p>
          {/if}
          {#if generating}
            <span class="muted small" data-testid="bin-generating">Generating…</span>
          {/if}
        </div>

        <div class="split">
          <div class="pane pane-2d" data-testid="layout-pane" role="presentation" ondblclick={editLabel}>
            <div class="fill">
              {#if grid && placements.length > 0}
                <LayoutPlane
                  bind:this={plane}
                  {grid}
                  {placements}
                  tools={toolMap}
                  {insetMm}
                  {interior}
                  {collide}
                  {align}
                  {bounded}
                  {pocketRings}
                  {snapStep}
                  busy={planeBusy}
                  {channels}
                  {labels}
                  onlabel={(next) => void setLabels(next)}
                  onitems={(next, refit) => void setItems(next, refit)}
                  onplace={place}
                  onnudge={nudge}
                  onchannel={moveChannel}
                  onaddmenu={openAddMenu}
                  holes={holeMap}
                  onholes={(id, next) => void saveHoles(next, realId(id))}
                  activeId={tool.id}
                  onpick={(id) => switchActiveTool(realId(id))}
                />
              {:else}
                <p class="muted placeholder">
                  {#if tool.outline.length === 0}
                    Save an outline first.
                  {:else if placements.length === 0}
                    Tick a tool in the Tools section to lay out its pocket.
                  {:else if error}
                    Check the error in the drawer to build the bin.
                  {/if}
                </p>
              {/if}
            </div>
            {#if labelEdit}
              <input
                class="label-edit"
                aria-label="Label text"
                data-testid="label-edit"
                style:left={`${labelEdit.x}px`}
                style:top={`${labelEdit.y}px`}
                value={labels[labelEdit.index]?.text}
                {@attach (el) => {
                  el.focus();
                  el.select();
                }}
                onblur={(e) => commitLabel(e.currentTarget.value)}
                onkeydown={(e) => {
                  if (e.key === 'Enter') commitLabel(e.currentTarget.value);
                  else if (e.key === 'Escape') labelEdit = null;
                }}
              />
            {/if}
            <BinPlanePill
              bind:snapStep
              helpOpen={pillHelp}
              busy={planeBusy}
              {collide}
              ontogglecollide={() => ((collide = !collide), void request('keep'))}
              {align}
              ontogglealign={toggleAlign}
              {bounded}
              ontogglebounded={toggleBounded}
              canAdd={!!plane}
              canRecenter={placements.length > 0}
              addOpen={addMenu !== null && !addMenu.screen}
              onadd={toggleAddMenu}
              onrecenter={() => void fit()}
              ontogglehelp={() => (pillHelp = !pillHelp)}
            />
            {#if addMenu}
              <div
                class={{ 'hole-menu': true, context: !!addMenu.screen }}
                style:--menu-x={addMenu.screen ? `${addMenu.screen.x}px` : undefined}
                style:--menu-y={addMenu.screen ? `${addMenu.screen.y}px` : undefined}
                style:--menu-h={`${menuHeight + 8}px`}
                bind:offsetHeight={menuHeight}
                bind:this={addMenuEl}
                role="group"
                aria-label={addMenu.picked ? 'Layout' : 'Add Notch'}
                data-testid="finger-hole-menu"
              >
                {#each menuRows as row (row.label)}
                  <button
                    type="button"
                    class={{ row: true, line: row.line }}
                    disabled={row.off}
                    onclick={() => chooseAction(row.run)}
                  >
                    <span>{row.label}</span>
                    {#if row.keys}<kbd>{row.keys}</kbd>{/if}
                  </button>
                {/each}
                <!-- a right click drops the shapes down on request; the pill's button opens on them -->
                <div class="shapes">
                  {#if addMenu.screen}
                    <button
                      type="button"
                      class="row"
                      aria-expanded={!!addMenu.notch}
                      onclick={() => addMenu && (addMenu.notch = !addMenu.notch)}
                    >
                      <span>Add Notch</span>
                      <span aria-hidden="true">{addMenu.notch ? '▴' : '▾'}</span>
                    </button>
                  {/if}
                  {#if !addMenu.screen || addMenu.notch}
                    {#each HOLE_SHAPES as shape (shape)}
                      {@const icon = shapeIcon(shape)}
                      <button type="button" class="shape" onclick={() => chooseHole(shape)}>
                        <svg viewBox={icon.box} aria-hidden="true"><path d={icon.d} /></svg>
                        <span>{shapeLabel(shape)}</span>
                      </button>
                    {/each}
                  {/if}
                </div>
              </div>
            {/if}
          </div>
          <div class="pane pane-3d">
            <div class="fill">
              <BinViewer url={binResult?.url ?? null} />
            </div>
          </div>
        </div>
      </div>
    </div>
  {/if}
</section>

<style>
  .binview {
    min-width: 0;
  }
  h4 {
    margin: 0 0 0.4rem;
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--muted);
    font-weight: 600;
  }
  h5 {
    margin: 0.2rem 0 0.1rem;
    font-size: var(--text-sm);
    color: var(--muted);
    font-weight: 600;
  }
  .muted {
    color: var(--muted);
  }
  .small {
    font-size: var(--text-xs);
  }
  .layout {
    display: grid;
    grid-template-columns: clamp(260px, 24vw, 380px) minmax(0, 1fr);
    gap: var(--space-4);
    align-items: stretch;
    min-height: calc(100vh - 120px);
  }
  .layout.collapsed {
    grid-template-columns: 40px minmax(0, 1fr);
  }
  .drawer {
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--panel);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    position: sticky;
    top: 0.5rem;
    max-height: calc(100vh - 100px);
    min-height: calc(100vh - 100px);
    align-self: start;
  }
  .drawer-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4);
    border-bottom: 1px solid var(--line);
  }
  .drawer-title {
    font-size: var(--text-sm);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--muted);
    font-weight: 600;
  }
  .drawer-toggle {
    background: none;
    border: none;
    color: var(--muted);
    padding: 0.1rem 0.3rem;
    font-size: var(--text-sm);
  }
  .drawer-toggle:hover {
    color: var(--text);
  }
  .drawer-body {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4) var(--space-5);
    overflow-y: auto;
    flex: 1;
    min-height: 0;
  }
  .drawer-fields {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    border: 0;
    margin: 0;
    padding: 0;
    min-width: 0;
  }
  .tools-group ul {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }
  .tool-item {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 0.1rem 0.35rem;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
  }
  .tool-item.placed {
    background: var(--elevated);
    border-color: var(--line-2);
  }
  .tool-item.active {
    background: var(--accent-muted);
    border-color: var(--accent);
  }
  .tool-count {
    display: flex;
    flex: 0 0 auto;
    align-items: center;
    border: 1px solid var(--line-2);
    border-radius: var(--radius-sm);
    overflow: hidden;
  }
  .tool-count button,
  .tool-count input {
    height: 1.6rem;
    margin: 0;
    padding: 0;
    border: 0;
    border-radius: 0;
    background: transparent;
    text-align: center;
    font-size: var(--text-xs);
  }
  .tool-count button {
    width: 1.6rem;
  }
  .tool-count input {
    width: 1.8rem;
    appearance: textfield;
  }
  .tool-count input::-webkit-inner-spin-button {
    appearance: none;
  }
  .tool-select {
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    text-align: left;
    font-size: var(--text-sm);
    padding: 0.25rem 0.35rem;
    background: none;
    border: none;
    color: var(--muted);
  }
  .tool-item.placed .tool-select {
    color: var(--text);
  }
  .tool-item.active .tool-select {
    color: var(--text);
    font-weight: 600;
  }
  /* The tool's own trace beside its name: a small square the outline fits inside. */
  .tool-thumb {
    flex: 0 0 36px;
    width: 36px;
    height: 36px;
  }
  .tool-name {
    flex: 1 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tool-meta {
    flex: 0 0 auto;
    color: var(--muted);
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
  }
  .sec {
    border-top: 1px solid var(--line);
    padding: var(--space-3) 0 var(--space-2);
  }
  .sec > summary {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    cursor: pointer;
    list-style: none;
  }
  .sec > summary::-webkit-details-marker {
    display: none;
  }
  .sec > summary::before {
    content: '▸';
    color: var(--muted);
    font-size: var(--text-xs);
  }
  .sec[open] > summary::before {
    content: '▾';
  }
  .sec-name {
    font-size: var(--text-md);
    font-weight: 600;
    white-space: nowrap;
  }
  .sec-val {
    margin-left: auto;
    color: var(--muted);
    font-family: inherit;
    font-variant-numeric: tabular-nums;
    font-size: var(--text-xs);
    text-align: right;
  }
  .sec-body {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding-top: var(--space-3);
  }
  .adv summary {
    cursor: pointer;
    font-size: var(--text-xs);
  }
  .adv .fields {
    padding-top: var(--space-2);
  }
  .sec-body input {
    width: 100%;
  }
  .sec-body label {
    font-size: var(--text-xs);
  }
  /* The fields of a group share one wrapping row: they fill the drawer's width before
     stacking, each keeping a usable minimum (two per row at 380 px, one at 260 px). */
  .fields {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-3) var(--space-4);
  }
  /* the size's kind over its two cell counts, side by side */
  .size-fields {
    display: grid;
    grid-template-columns: 1fr 1fr;
  }
  .size-fields > :first-child {
    grid-column: 1 / -1;
  }
  .btn-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .readout {
    margin: 0;
    color: var(--muted);
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
  }
  .switch-field {
    position: relative;
    display: flex;
    align-items: center;
    flex: 1 1 8rem;
    min-width: 0;
  }
  .switch {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    flex: 1 1 auto;
    min-height: var(--control-h);
    color: var(--text);
    font-size: var(--text-sm);
    margin: 0;
    cursor: pointer;
  }
  .switch input {
    position: absolute;
    opacity: 0;
    width: 0;
    height: 0;
  }
  .switch-track {
    position: relative;
    flex: 0 0 auto;
    width: 2.4rem;
    height: 1.3rem;
    border-radius: 999px;
    background: var(--line-2);
    transition: background 0.15s ease;
  }
  .switch-track::after {
    content: '';
    position: absolute;
    top: 2px;
    left: 2px;
    width: calc(1.3rem - 4px);
    height: calc(1.3rem - 4px);
    border-radius: 50%;
    background: var(--muted);
    transition:
      transform 0.15s ease,
      background 0.15s ease;
  }
  .switch input:checked + .switch-track {
    background: var(--accent-muted);
  }
  .switch input:checked + .switch-track::after {
    transform: translateX(1.1rem);
    background: var(--accent);
  }
  .switch input:focus-visible + .switch-track {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .switch-text {
    white-space: nowrap;
  }
  /* A finger hole row: a compact wrapping card of labelled fields. */
  .hole-row {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-2) var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--glass);
  }
  .hole-row .field {
    flex: 1 1 4.5rem;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .hole-row .field.shape {
    flex: 1 1 6.5rem;
  }
  .hole-row label {
    margin: 0;
    font-size: var(--text-xs);
  }
  .hole-row input,
  .hole-row select {
    width: 100%;
    font-size: var(--text-sm);
    padding: 0.3rem 0.45rem;
  }
  .hole-row > button {
    flex: 0 0 auto;
    align-self: flex-end;
    font-size: var(--text-xs);
    padding: 0.3rem 0.55rem;
  }
  .hole-actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .hole-actions button {
    font-size: var(--text-xs);
    padding: 0.3rem 0.6rem;
  }
  .placed-count {
    font-size: var(--text-xs);
    margin: 0.1rem 0;
  }
  .sec-body > button {
    align-self: flex-start;
    font-size: var(--text-xs);
    padding: 0.3rem 0.6rem;
  }
  .error {
    color: var(--danger);
    margin: 0.2rem 0 0;
    font-size: var(--text-xs);
  }
  .workspace {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    min-height: 0;
  }
  .ws-head {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.75rem;
  }
  .tool-line {
    margin: 0;
    font-size: var(--text-sm);
  }
  .info {
    color: var(--accent);
    font-variant-numeric: tabular-nums;
    margin: 0;
    font-size: var(--text-sm);
  }
  .ws-head a {
    color: var(--accent);
    font-size: var(--text-sm);
  }
  .split {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.75rem;
    align-items: stretch;
    flex: 1;
    min-height: 0;
  }
  /* The panes take the height the drawer leaves: the plane and the 3D view fill their pane
     instead of sizing it (an SVG with a viewBox would otherwise grow to its own aspect). */
  .pane {
    position: relative;
    min-width: 0;
    min-height: 460px;
  }
  .fill {
    position: absolute;
    inset: 0;
    display: grid;
  }
  .placeholder {
    margin: auto;
  }
  @media (max-width: 900px) {
    .layout,
    .layout.collapsed {
      grid-template-columns: 1fr;
    }
    .split {
      grid-template-columns: 1fr;
    }
  }

  .box-preview {
    height: 9rem;
  }
  .label-edit {
    position: fixed;
    z-index: 6;
    width: 10rem;
    transform: translate(-50%, -50%);
  }
  .hole-menu {
    position: absolute;
    top: 3.4rem;
    left: calc(50% - 7rem);
    z-index: 6;
    width: 14rem;
    max-height: 100vh;
    overflow-y: auto;
    padding: 0.25rem;
    border: 1px solid var(--line-2);
    border-radius: var(--radius);
    background: var(--elevated);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45);
    font-size: var(--text-xs);
  }
  .hole-menu.context {
    position: fixed;
    left: clamp(0px, var(--menu-x), calc(100vw - 14rem));
    top: clamp(0px, var(--menu-y), calc(100vh - var(--menu-h)));
  }
  .hole-menu button {
    margin: 0;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    font-size: inherit;
  }
  .hole-menu button:not(:disabled):hover,
  .hole-menu button:focus-visible {
    background: var(--accent-muted);
  }
  .hole-menu button:disabled {
    opacity: 0.4;
  }
  .hole-menu .row {
    display: flex;
    width: 100%;
    justify-content: space-between;
    padding: 0.25rem 0.5rem;
  }
  .hole-menu .line {
    border-top: 1px solid var(--line-2);
    border-radius: 0;
  }
  .hole-menu kbd {
    color: var(--muted);
    font: inherit;
  }
  .shapes {
    border-top: 1px solid var(--line-2);
  }
  .shapes:first-child {
    border-top: 0;
  }
  .shapes .shape {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    width: 100%;
    padding: 0.25rem 0.75rem;
    text-transform: capitalize;
  }
  .shapes svg {
    width: 1.4rem;
    height: 1.4rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
  }
  .shapes path {
    vector-effect: non-scaling-stroke;
  }
</style>

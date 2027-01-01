<script lang="ts">
  import type { Label } from '../lib/api';
  import {
    createBin,
    deleteBin,
    generateBinForTool,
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
  import { matchBinShortcut } from '../lib/binShortcuts';
  import { formatBinInfo, outlineBox } from '../lib/outline';
  import { alignedNote } from '../lib/summary';
  import { notchFromOutline } from '../lib/holes';
  import {
    HOLE_SHAPES,
    cutHeight,
    cutWidth,
    cutWithShape,
    shapeLabel,
    sizedByRadius,
  } from '../lib/holeShape';
  import {
    GRID_PITCH_MM,
    clampChannelCentre,
    clampPlacement,
    parseGrid,
    parseInset,
    parseInterior,
    parsePlacements,
    type Grid,
  } from '../lib/layout';
  import {
    addPlacement,
    binBody,
    carryPinnedChannels,
    channelAtBinCentre,
    channelWithDepth,
    channelWithShape,
    channelWithSize,
    channelsSummary,
    gridFor,
    modeFor,
    removePlacement,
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
  import LayoutPlane from './LayoutPlane.svelte';
  import ToolThumb from './ToolThumb.svelte';
  import SliderField from './SliderField.svelte';

  let {
    tool,
    tools = [],
    busy,
    initialBin,
    onupdated,
    onselect,
  }: {
    tool: Tool | null;
    /** Every stored tool: the drawer lists them and the board can hold several. */
    tools?: Tool[];
    busy: boolean;
    /** A bin the app already generated (right after the tool was created). */
    initialBin: BinResult | null;
    onupdated: (tool: Tool) => void;
    /** Pick another tool from the drawer's list. */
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
  /** Snap a dropped tool to this step (0 = off). */
  let snapStep = $state(0);
  /** The step the G key restores when snap is off. */
  let lastSnap = $state(1);
  /** Whether the plane's ? key list is open. */
  let pillHelp = $state(false);
  /** An arrow-key burst coalesces into one request (trailing debounce). */
  let nudgeTimer: ReturnType<typeof setTimeout> | null = null;
  /** A margin-slider drag coalesces into one rebuild (trailing debounce). */
  let marginTimer: ReturnType<typeof setTimeout> | null = null;

  /** The stored bin this board is (null until the first change is written) and its write state. */
  let savedBinId = $state<number | null>(null);
  let saveState = $state<'idle' | 'saving' | 'saved' | 'failed'>('idle');
  let saveTimer: ReturnType<typeof setTimeout> | null = null;
  let writeSeq = 0;
  /** What the stored row holds: a board identical to this is not written again. */
  let lastSaved: BoardSnapshot | null = null;

  // Bin options: the defaults are the backend's (lip + magnets on, depth 20, clearance 1).
  let heightUnits = $state('4');
  let cutoutDepth = $state('20');
  let clearance = $state('1');
  let chamfer = $state('0');
  let padding = $state('0');
  let margin = $state('5');
  let magnets = $state(true);
  let lip = $state(true);

  // The tool's finger holes (the Tool group's list): a change posts the whole list.
  let holesBusy = $state(false);
  let holesError = $state<string | null>(null);
  const holes = $derived(tool?.finger_holes ?? []);

  const outline = $derived(tool?.outline ?? []);
  const toolMap = $derived(new Map(tools.map((t) => [t.id, t.outline])));
  /** The interior the plane draws and the clamps use: the API's last answered inset, or the
   *  margin the slider now names when that is larger (the wall/lip rule is the API's floor). */
  const insetMm = $derived(Math.max(parseInset(binResult?.inset) ?? 0, Number(margin) || 0));
  /** The interior the API clipped to (the keep-out drawn and the clip rect), when it reported one. */
  const interior = $derived(parseInterior(binResult?.interior ?? null));
  const unplaced = $derived(
    tools.filter(
      (t) => t.outline.length >= 3 && !placements.some((p) => p.tool_id === t.id),
    ),
  );

  /** Post the board. `fit` omits the grid (the API sizes it and centres the group); `keep`
   *  names the grid so the placements are honoured exactly as sent. A user change is queued
   *  for the store; a board that was just loaded is not. */
  async function request(mode: 'fit' | 'keep', save = true) {
    if (placements.length === 0) return;
    const opts = options();
    if (!validateOptions(opts)) return;
    const mine = ++seq;
    generating = true;
    error = null;
    try {
      const asked = gridFor(mode, grid);
      const [res, answer] = await Promise.all([
        layoutBin(asked, placements, opts),
        layoutRings(asked, placements, opts),
      ]);
      if (mine !== seq) {
        URL.revokeObjectURL(res.url);
        return;
      }
      if (binResult) URL.revokeObjectURL(binResult.url);
      binResult = res;
      pocketRings = new Map(
        answer.pockets.map((r, i) => [
          r.tool_id,
          {
            ring: r.outer.map(([x, y]) => ({ x, y })),
            margin: (r.margin ?? []).map(([x, y]) => ({ x, y })),
            at: answer.placements[i] ?? placements[i],
          },
        ]),
      );
      // the API clamps a channel's centre into the wall keep-out: adopt where it cut
      if (answer.channels.length === channels.length) channels = answer.channels;
      if (answer.labels && answer.labels.length === labels.length) labels = answer.labels;
      const g = parseGrid(res.grid);
      if (g) grid = g;
      // adopt where the API actually cut: after a fit the group has been re-centred
      const answered = parsePlacements(res.placements);
      if (answered && answered.length === placements.length) {
        // a tool the answer moved (a fit re-centres the group, the margin shifts one) carries
        // the channels pinned to it
        const before = placements;
        for (const next of answered) {
          const prev = before.find((p) => p.tool_id === next.tool_id);
          if (prev) channels = carryPinnedChannels(channels, next.tool_id, prev, next);
        }
        placements = answered;
      }
      if (save) {
        recordBoardState();
        queueSave();
      }
    } catch (e) {
      if (mine === seq) error = e instanceof Error ? e.message : String(e);
    } finally {
      if (mine === seq) generating = false;
    }
  }

  /** The board as an undoable snapshot, or null when there is nothing on it. */
  function boardState(): BoardState | null {
    if (!grid || placements.length === 0) return null;
    const opts = options();
    return {
      grid,
      placements,
      channels,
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
    grid = st.grid;
    placements = st.placements;
    channels = st.channels;
    labels = st.labels ?? [];
    heightUnits = String(st.height_units);
    cutoutDepth = String(st.cutout_depth);
    clearance = String(st.clearance);
    chamfer = String(st.cutout_chamfer);
    magnets = st.magnets;
    lip = st.stacking_lip;
    padding = String(st.padding);
    margin = String(st.margin_mm);
    await request('keep', false);
    queueSave();
  }

  let canUndoHistory = $derived(boardHistory !== null && canUndoBoard(boardHistory));
  let canRedoHistory = $derived(boardHistory !== null && canRedoBoard(boardHistory));

  /** Undo one board change. */
  async function undoBoardNow() {
    if (!boardHistory || historyBusy) return;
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
    if (!boardHistory || historyBusy) return;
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
      channels,
      labels,
    };
  }

  /** Write the board: POST the first time, PUT after. A stale write is dropped; a board
   *  identical to the stored row is not written at all. */
  async function saveNow() {
    const snap = snapshot();
    if (!snap) return;
    if (lastSaved && sameBoard(snap, lastSaved)) return;
    const body = binBody(snap);
    const mine = ++writeSeq;
    saveState = 'saving';
    try {
      const row = savedBinId === null ? await createBin(body) : await updateBin(savedBinId, body);
      if (mine !== writeSeq) return;
      savedBinId = row.id;
      lastSaved = snap;
      saveState = 'saved';
    } catch {
      if (mine !== writeSeq) return;
      saveState = 'failed';
    }
  }

  /** Store the board about 400 ms after the last change lands. */
  function queueSave() {
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      saveTimer = null;
      void saveNow();
    }, 400);
  }

  /** Write a pending save now (a pending one only; a clean board costs nothing). */
  async function flushSave() {
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
      await saveNow();
    }
  }

  /** Show a stored bin: its grid, placements and options, and the mesh rebuilt from them. */
  function adopt(row: SavedBin) {
    savedBinId = row.id;
    grid = { x: row.grid_x, y: row.grid_y };
    placements = row.placements;
    heightUnits = String(row.height_units);
    cutoutDepth = String(row.cutout_depth);
    clearance = String(row.clearance);
    chamfer = String(row.cutout_chamfer);
    magnets = row.magnets;
    lip = row.stacking_lip;
    padding = String(row.padding ?? 0);
    margin = String(row.margin_mm ?? 5);
    channels = row.channels ?? [];
    saveState = 'idle';
    lastSaved = snapshot();
    resetHistory();
    void request('keep', false);
  }

  /** Selecting a tool opens the bin that holds it; with none it starts a fresh board with
   *  that tool alone. Nothing is written on load — a row appears on the first change. */
  async function loadTool(t: Tool) {
    await flushSave();
    if (shownId !== t.id) return;
    let rows: SavedBin[] = [];
    try {
      rows = await listBins(t.id);
    } catch {
      rows = [];
    }
    if (shownId !== t.id) return;
    if (rows.length > 0) {
      adopt(rows[0]);
      return;
    }
    savedBinId = null;
    lastSaved = null;
    saveState = 'idle';
    if (initialBin) {
      // the bin built right after the trace: show it as it is, centred on its grid
      binResult = initialBin;
      const g = parseGrid(initialBin.grid);
      grid = g;
      placements =
        t.outline.length >= 3
          ? [seedPlacement(t.id, g, t.outline, parseInset(initialBin.inset) ?? 0)]
          : [];
      resetHistory();
      return;
    }
    if (binResult) {
      URL.revokeObjectURL(binResult.url);
      binResult = null;
    }
    grid = null;
    placements = [];
    if (t.outline.length < 3) return;
    placements = [seedPlacement(t.id, null, t.outline, insetMm)];
    void request('keep', false).then(() => resetHistory());
  }

  // A different tool opens its bin; the board is no longer whatever the last tool showed.
  let shownId: number | null | undefined = undefined;
  $effect(() => {
    const id = tool?.id ?? null;
    if (id === shownId) return;
    shownId = id;
    turnDeg = '0';
    turnNote = null;
    turnError = null;
    error = null;
    if (!tool) return;
    void loadTool(tool);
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

  // The plane's keys: V (select), C (channel), G (snap) and ? (the key list). A text field
  // keeps its letters; Ctrl+Z and friends are the board history's.
  $effect(() => {
    const onkey = (event: KeyboardEvent) => {
      const el = event.target as HTMLElement | null;
      const tag = el?.tagName?.toLowerCase();
      if (tag === 'input' || tag === 'textarea' || tag === 'select' || el?.isContentEditable) return;
      const hit = matchBinShortcut(event);
      if (!hit) return;
      event.preventDefault();
      if (hit === 'channel') {
        if (!generating && grid) void addChannel();
      } else if (hit === 'snap') {
        toggleSnap();
      } else if (hit === 'shortcuts') {
        pillHelp = !pillHelp;
      }
      // 'select' is the plane's only mode: V keeps it.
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
      channels,
      labels,
    };
  }

  function validateOptions(opts: BinOptions): boolean {
    if (!Number.isFinite(opts.height_units) || (opts.height_units ?? 0) <= 0) {
      error = 'height units must be a positive number';
      return false;
    }
    if (!Number.isFinite(opts.cutout_depth) || (opts.cutout_depth ?? 0) <= 0) {
      error = 'cutout depth must be a positive number';
      return false;
    }
    if (!Number.isFinite(opts.clearance) || (opts.clearance ?? 0) < 0) {
      error = 'clearance must be zero or more';
      return false;
    }
    if (!Number.isFinite(opts.margin_mm) || (opts.margin_mm ?? 0) < 0) {
      error = 'margin must be zero or more';
      return false;
    }
    return true;
  }

  /** Turn the stored outline by the field's degrees and rebuild the bin around it. */
  async function turnOutline() {
    if (!tool) return;
    const deg = Number(turnDeg);
    if (!Number.isFinite(deg)) {
      turnError = 'the turn must be a number of degrees';
      return;
    }
    turnBusy = true;
    try {
      const updated = await turnTool(tool.id, deg);
      onupdated(updated);
      turnDeg = '0';
      turnNote = null;
      turnError = null;
      await request('keep');
    } catch (e) {
      turnError = e instanceof Error ? e.message : String(e);
    } finally {
      turnBusy = false;
    }
  }

  /** Straighten the stored outline: the API turns its long axis plumb and says by how much. */
  async function straightenOutline() {
    if (!tool) return;
    turnBusy = true;
    try {
      const res = await straightenTool(tool.id);
      onupdated(res.tool);
      turnNote = alignedNote(res.turned_deg);
      turnError = null;
      await request('keep');
    } catch (e) {
      turnError = e instanceof Error ? e.message : String(e);
    } finally {
      turnBusy = false;
    }
  }

  /** Post the tool's finger holes, then rebuild the board so the bin shows the notch. */
  async function saveHoles(next: Cut[]) {
    if (!tool) return;
    holesBusy = true;
    holesError = null;
    try {
      const updated = await setFingerHoles(tool.id, next);
      onupdated(updated);
      await request('keep');
    } catch (e) {
      holesError = e instanceof Error ? e.message : String(e);
    } finally {
      holesBusy = false;
    }
  }

  /** Add the pinch notch at the tool's long edge (a hole at the centre cuts nothing). */
  async function addNotch() {
    if (!tool) return;
    const cut = notchFromOutline(tool.outline);
    if (!cut) {
      holesError = 'the tool needs an outline before a notch can be placed';
      return;
    }
    await saveHoles([...holes, cut]);
  }

  /** Change one hole's radius, keeping its placement and shape. */
  async function setHoleRadius(i: number, value: string) {
    const r = Number(value);
    if (!Number.isFinite(r) || r <= 0) {
      holesError = 'radius must be a positive number';
      return;
    }
    const next = holes.map((h, k) => (k === i ? { ...h, radius: r } : h));
    await saveHoles(next);
  }

  /** Remove one hole. */
  async function removeHole(i: number) {
    await saveHoles(holes.filter((_, k) => k !== i));
  }

  /** Change one side (width or height) of a size-by-extent hole. */
  async function setHoleSide(i: number, side: 'width' | 'height', value: string) {
    const v = Number(value);
    if (!Number.isFinite(v) || v <= 0) {
      holesError = 'that side must be a positive number';
      return;
    }
    const next = holes.map((h, k) => (k === i ? { ...h, [side]: v } : h));
    await saveHoles(next);
  }

  /** Change one hole's shape, keeping the footprint and depth the shape family allows. */
  async function setHoleShape(i: number, shape: string) {
    const next = holes.map((h, k) => (k === i ? cutWithShape(h, shape as Cut['shape']) : h));
    await saveHoles(next);
  }

  /** Change (or clear, with an empty string) one hole's depth override. */
  async function setHoleDepth(i: number, value: string) {
    const text = value.trim();
    let depth: number | null = null;
    if (text !== '') {
      const d = Number(text);
      if (!Number.isFinite(d) || d <= 0) {
        holesError = 'depth must be a positive number';
        return;
      }
      depth = d;
    }
    const next = holes.map((h, k) => (k === i ? { ...h, depth_override: depth } : h));
    await saveHoles(next);
  }

  /** Drop a pending nudge burst: whatever action comes next posts the board itself. */
  function flushNudge() {
    if (nudgeTimer) {
      clearTimeout(nudgeTimer);
      nudgeTimer = null;
    }
  }

  /** A drag keeps the grid; a turn can need a wider one, so it fits (see modeFor). */
  async function place(next: Placement, gridHint?: Grid | null) {
    flushNudge();
    const prev = placements.find((p) => p.tool_id === next.tool_id);
    if (prev) channels = carryPinnedChannels(channels, next.tool_id, prev, next);
    placements = upsertPlacement(placements, next);
    // a reset carries the grid the element was in, so the restore is exact (no refit)
    if (gridHint) grid = gridHint;
    await request(gridHint ? 'keep' : prev ? modeFor(prev, next) : 'keep');
  }

  /** An arrow nudge moves the board at once; the request lands once the burst settles. */
  function nudge(next: Placement) {
    const prev = placements.find((p) => p.tool_id === next.tool_id);
    if (prev) channels = carryPinnedChannels(channels, next.tool_id, prev, next);
    placements = upsertPlacement(placements, next);
    if (nudgeTimer) clearTimeout(nudgeTimer);
    nudgeTimer = setTimeout(() => {
      nudgeTimer = null;
      void request('keep');
    }, 300);
  }

  /** Add a stored tool to the board; the grid fits the group again. */
  async function add(toolId: number) {
    flushNudge();
    const t = tools.find((x) => x.id === toolId);
    if (!t || placements.some((p) => p.tool_id === toolId)) return;
    placements = addPlacement(placements, toolId, t.outline, toolMap, grid, insetMm);
    await request('fit');
  }

  /** Take a tool off the board; the last one deletes the stored bin and clears the view. */
  async function removePlaced(toolId: number) {
    flushNudge();
    // a channel pinned to the tool that leaves is freed, not deleted
    channels = channels.map((c) => (c.pinned_to === toolId ? { ...c, pinned_to: null } : c));
    placements = removePlacement(placements, toolId);
    if (placements.length === 0) {
      if (binResult) URL.revokeObjectURL(binResult.url);
      binResult = null;
      error = null;
      const id = savedBinId;
      savedBinId = null;
      lastSaved = null;
      if (saveTimer) {
        clearTimeout(saveTimer);
        saveTimer = null;
      }
      saveState = 'idle';
      if (id !== null) {
        try {
          await deleteBin(id);
        } catch {
          // the row is already gone
        }
      }
      return;
    }
    await request('fit');
  }

  /** Discard the board: delete its stored row, if any, and clear the view. */
  /** Empty the board and delete its stored row (also what a redo of a discard does). */
  async function discardBoard() {
    flushNudge();
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    const id = savedBinId;
    savedBinId = null;
    lastSaved = null;
    saveState = 'idle';
    if (id !== null) {
      try {
        await deleteBin(id);
      } catch {
        // the row is already gone
      }
    }
    if (binResult) URL.revokeObjectURL(binResult.url);
    binResult = null;
    placements = [];
    channels = [];
    grid = null;
    error = null;
  }

  /** Discard the board as ONE undoable history entry (New bin). */
  async function newBin() {
    flushNudge();
    if (boardHistory !== null) {
      boardHistory = recordDiscard(boardHistory);
    }
    await discardBoard();
  }

  async function fit() {
    flushNudge();
    await request('fit');
  }

  /** Add a channel scoop at the bin's centre and rebuild the board. */
  function addLabel() {
    const g = grid;
    const x = g ? (g.x * 42) / 2 : 21;
    const y = g ? (g.y * 42) / 2 : 21;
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
    void request('keep');
  }

  function removeLabel(i: number) {
    labels = labels.filter((_, k) => k !== i);
    void request('keep');
  }

  async function setLabels(next: Label[]) {
    labels = next;
    await request('keep');
  }

  async function addChannel() {
    const cut = channelAtBinCentre(grid);
    if (!cut) return;
    channels = [...channels, cut];
    await request('keep');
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
   *  inside it) and the board is rebuilt once the drag settles. */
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
    if (marginTimer) clearTimeout(marginTimer);
    marginTimer = setTimeout(() => {
      marginTimer = null;
      void request('keep');
    }, 300);
  }

  /** Remove one channel and rebuild the board. */
  async function removeChannel(i: number) {
    channels = channels.filter((_, k) => k !== i);
    await request('keep');
  }

  /** A channel moved on the plane: take the new list and rebuild the board. */
  async function moveChannel(next: Cut[]) {
    channels = next;
    await request('keep');
  }

  /** Clear every channel and rebuild the board. */
  async function clearChannels() {
    channels = [];
    await request('keep');
  }

  /** Pin a channel to a placed tool (or free it): a pinned channel rides the tool's moves. */
  async function setChannelPin(i: number, value: string) {
    const pin = value === '' ? null : Number(value);
    channels = channels.map((c, k) => (k === i ? { ...c, pinned_to: pin } : c));
    await request('keep');
  }

  /** Change one channel's shape, keeping its centre and depth. */
  async function setChannelShape(i: number, shape: string) {
    channels = channels.map((ch, k) =>
      k === i ? channelWithShape(ch, shape as Cut['shape']) : ch,
    );
    await request('keep');
  }

  /** Change one channel's width or height. */
  async function setChannelSize(i: number, side: 'width' | 'height', value: string) {
    const v = Number(value);
    if (!Number.isFinite(v) || v <= 0) return;
    channels = channels.map((ch, k) => (k === i ? channelWithSize(ch, side, v) : ch));
    await request('keep');
  }

  /** Change (or clear, with an empty string) one channel's depth override. */
  async function setChannelDepth(i: number, value: string) {
    const text = value.trim();
    let depth: number | null = null;
    if (text !== '') {
      const d = Number(text);
      if (!Number.isFinite(d) || d <= 0) return;
      depth = d;
    }
    channels = channels.map((ch, k) => (k === i ? channelWithDepth(ch, depth) : ch));
    await request('keep');
  }

  async function generate(event?: SubmitEvent) {
    event?.preventDefault();
    if (!tool) return;
    if (placements.length > 0 && grid) {
      await request('keep');
      return;
    }
    const opts = options();
    if (!validateOptions(opts)) return;
    generating = true;
    error = null;
    try {
      const res = await generateBinForTool(tool.id, opts);
      if (binResult) URL.revokeObjectURL(binResult.url);
      binResult = res;
      const g = parseGrid(res.grid);
      grid = g;
      if (tool.outline.length >= 3) {
        placements = [seedPlacement(tool.id, g, tool.outline, parseInset(res.inset) ?? 0)];
      }
      recordBoardState();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
      binResult = null;
    } finally {
      generating = false;
    }
  }

  const clearanceMm = $derived(Number(clearance));
  /** The cutout depth slider: the API's 5 mm floor to the ceiling its last answer reported. */
  const depthRange = $derived(depthSlider(parseMaxDepth(binResult?.maxDepth ?? null)));
  const gridSize = $derived(
    grid ? `${grid.x * GRID_PITCH_MM} × ${grid.y * GRID_PITCH_MM} mm` : null,
  );
</script>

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
          <form class="drawer-form" onsubmit={generate}>
            <div class="drawer-body">
              <section class="tools-group" data-testid="tool-list">
                <h4>Tools</h4>
                <ul>
                  {#each tools as t (t.id)}
                    <li>
                      <button
                        type="button"
                        class={t.id === tool.id ? 'active' : ''}
                        onclick={() => onselect?.(t.id)}
                        data-testid="tool-row"
                      >
                        <span class="tool-thumb" data-testid="tool-thumb">
                          <ToolThumb points={t.outline} strokePx={1.1} />
                        </span>
                        <span class="tool-name">{t.name}</span>
                        <span class="muted">{t.thickness_mm === null ? '—' : `${t.thickness_mm} mm`}</span>
                      </button>
                    </li>
                  {:else}
                    <li class="muted">No tools yet.</li>
                  {/each}
                </ul>
              </section>

              <details class="sec" open data-testid="sec-dimensions">
                <summary>
                  <span class="sec-name">Dimensions</span>
                  <span class="sec-val" data-testid="summary-dimensions">
                    {dimensionsSummary(Number(heightUnits), grid, true, Number(margin))}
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
                      oninput={(v) => (heightUnits = v)}
                    />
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
                  <p class="readout" data-testid="grid-readout">
                    {#if grid}
                      {grid.x}×{grid.y} grid · {gridSize}
                    {:else}
                      grid is fitted when the bin is generated
                    {/if}
                  </p>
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
                  <div class="fields">
                    <SliderField
                      id="cutout-depth"
                      label="Cutout depth"
                      help={PARAM_HINTS.cutout_depth}
                      unit="mm"
                      value={cutoutDepth}
                      range={depthRange}
                      testid="cutout-depth"
                      oninput={(v) => (cutoutDepth = v)}
                    />
                    <SliderField
                      id="chamfer"
                      label="Top chamfer"
                      help={PARAM_HINTS.chamfer}
                      unit="mm"
                      value={chamfer}
                      range={CHAMFER_RANGE}
                      testid="chamfer"
                      oninput={(v) => (chamfer = v)}
                    />
                    <SliderField
                      id="clearance"
                      label="Clearance"
                      help={PARAM_HINTS.clearance}
                      unit="mm"
                      value={clearance}
                      range={CLEARANCE_RANGE}
                      testid="clearance"
                      oninput={(v) => (clearance = v)}
                    />
                    <SliderField
                      id="tool-margin"
                      label="Tool margin"
                      help={PARAM_HINTS.tool_margin}
                      unit="mm"
                      value={padding}
                      range={PADDING_RANGE}
                      testid="tool-margin"
                      oninput={(v) => (padding = v)}
                    />
                  </div>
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
                  {#each unplaced as t (t.id)}
                    <button
                      type="button"
                      onclick={() => add(t.id)}
                      disabled={generating}
                      data-testid={`add-tool-${t.id}`}
                    >
                      <span class="btn-thumb" data-testid="add-thumb">
                        <ToolThumb points={t.outline} strokePx={1} />
                      </span>
                      + {t.name}
                    </button>
                  {/each}
                  {#if placements.length > 0}
                    <button type="button" onclick={fit} disabled={generating} data-testid="fit-grid" title="Fit the grid to the placed tools">
                      Fit grid
                    </button>
                    <button type="button" onclick={newBin} disabled={generating} data-testid="new-bin" title="Discard this board and start a new bin">
                      New bin
                    </button>
                  {/if}
                  <button
                    type="button"
                    class="ghost"
                    onclick={undoBoardNow}
                    disabled={!canUndoHistory || generating || historyBusy}
                    data-testid="bin-undo"
                    title="Undo the last board change (Ctrl+Z)"
                  >Undo</button>
                  <button
                    type="button"
                    class="ghost"
                    onclick={redoBoardNow}
                    disabled={!canRedoHistory || generating || historyBusy}
                    data-testid="bin-redo"
                    title="Redo the last undone change (Ctrl+Shift+Z)"
                  >Redo</button>
                  </div>

                  <h5 title="A finger scoop that spans several pockets">Finger channels</h5>
                  <p class="muted small" data-testid="channels-summary">
                    {channelsSummary(channels)} — a scoop across several pockets
                  </p>
                  {#each channels as ch, i (i)}
                    <div class="hole-row" data-testid="channel-row">
                      <div class="field shape">
                        <label for="channel-shape-{i}">Shape</label>
                        <select
                          id="channel-shape-{i}"
                          class="hole-shape"
                          aria-label="Channel shape"
                          data-testid="channel-shape-select"
                          disabled={generating}
                          value={ch.shape}
                          onchange={(e) => setChannelShape(i, e.currentTarget.value)}
                        >
                          {#each HOLE_SHAPES as s (s)}
                            <option value={s}>{shapeLabel(s)}</option>
                          {/each}
                        </select>
                      </div>
                      {#if sizedByRadius(ch.shape)}
                        <span class="hole-shape readout" data-testid="channel-shape">{ch.shape} r{ch.radius}</span>
                      {:else}
                        <div class="field">
                          <label for="channel-width-{i}">Width (mm)</label>
                          <input
                            id="channel-width-{i}"
                            value={ch.width ?? ch.radius * 2}
                            inputmode="decimal"
                            data-testid="channel-width"
                            onchange={(e) => setChannelSize(i, 'width', e.currentTarget.value)}
                          />
                        </div>
                        <div class="field">
                          <label for="channel-height-{i}">Height (mm)</label>
                          <input
                            id="channel-height-{i}"
                            value={ch.height ?? ch.radius * 2}
                            inputmode="decimal"
                            data-testid="channel-height"
                            onchange={(e) => setChannelSize(i, 'height', e.currentTarget.value)}
                          />
                        </div>
                      {/if}
                      <div class="field">
                        <label for="channel-pin-{i}">Pinned to</label>
                        <select
                          id="channel-pin-{i}"
                          class="channel-pin"
                          data-testid="channel-pin"
                          disabled={generating}
                          value={ch.pinned_to ?? ''}
                          onchange={(e) => setChannelPin(i, e.currentTarget.value)}
                        >
                          <option value="">nothing</option>
                          {#each placements as p (p.tool_id)}
                            <option value={String(p.tool_id)}>
                              {tools.find((t) => t.id === p.tool_id)?.name ?? `tool ${p.tool_id}`}
                            </option>
                          {/each}
                        </select>
                      </div>
                      <div class="field">
                        <label for="channel-depth-{i}">Depth (mm)</label>
                        <input
                          id="channel-depth-{i}"
                          value={ch.depth_override ?? ''}
                          placeholder="bin"
                          inputmode="decimal"
                          data-testid="channel-depth"
                          onchange={(e) => setChannelDepth(i, e.currentTarget.value)}
                        />
                      </div>
                      <button
                        type="button"
                        class="ghost"
                        disabled={generating}
                        data-testid="channel-remove"
                        title="Remove this channel"
                        onclick={() => removeChannel(i)}
                      >Remove</button>
                    </div>
                  {/each}
                  <div class="hole-actions">
                    {#if channels.length > 0}
                      <button
                        type="button"
                        class="ghost"
                        disabled={generating}
                        data-testid="clear-channels"
                        onclick={() => clearChannels()}
                      >Clear channels</button>
                    {/if}
                  </div>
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
                  <h5 title="Notches cut into the pocket for your fingers">Finger holes</h5>
                  {#if holes.length === 0}
                    <p class="muted small" data-testid="holes-empty">No finger holes yet</p>
                  {/if}
                  {#each holes as h, i (i)}
                    <div class="hole-row" data-testid="hole-row">
                      <div class="field shape">
                        <label for="hole-shape-{i}">Shape</label>
                        <select
                          id="hole-shape-{i}"
                          class="hole-shape"
                          aria-label="Hole shape"
                          data-testid="hole-shape-select"
                          disabled={holesBusy}
                          value={h.shape}
                          onchange={(e) => setHoleShape(i, e.currentTarget.value)}
                        >
                          {#each HOLE_SHAPES as s (s)}
                            <option value={s}>{shapeLabel(s)}</option>
                          {/each}
                        </select>
                      </div>
                      {#if sizedByRadius(h.shape)}
                        <div class="field">
                          <label for="hole-radius-{i}">Radius (mm)</label>
                          <input
                            id="hole-radius-{i}"
                            value={h.radius}
                            inputmode="decimal"
                            data-testid="hole-radius"
                            onchange={(e) => setHoleRadius(i, e.currentTarget.value)}
                          />
                        </div>
                      {:else}
                        <div class="field">
                          <label for="hole-width-{i}">Width (mm)</label>
                          <input
                            id="hole-width-{i}"
                            value={cutWidth(h)}
                            inputmode="decimal"
                            data-testid="hole-width"
                            onchange={(e) => setHoleSide(i, 'width', e.currentTarget.value)}
                          />
                        </div>
                        <div class="field">
                          <label for="hole-height-{i}">Height (mm)</label>
                          <input
                            id="hole-height-{i}"
                            value={cutHeight(h)}
                            inputmode="decimal"
                            data-testid="hole-height"
                            onchange={(e) => setHoleSide(i, 'height', e.currentTarget.value)}
                          />
                        </div>
                      {/if}
                      <div class="field">
                        <label for="hole-depth-{i}">Depth (mm)</label>
                        <input
                          id="hole-depth-{i}"
                          value={h.depth_override ?? ''}
                          placeholder="pocket"
                          inputmode="decimal"
                          data-testid="hole-depth"
                          onchange={(e) => setHoleDepth(i, e.currentTarget.value)}
                        />
                      </div>
                      <button
                        type="button"
                        class="ghost"
                        disabled={holesBusy}
                        data-testid="hole-remove"
                        title="Remove this finger hole"
                        onclick={() => removeHole(i)}
                      >Remove</button>
                    </div>
                  {/each}
                  <div class="hole-actions">
                    <button
                      type="button"
                      disabled={holesBusy || !tool}
                      data-testid="add-notch"
                      title="Add a 44 x 26 mm notch at the deepest dip on the tool's long edge, else its middle"
                      onclick={() => addNotch()}
                    >+ Add notch</button>
                    {#if holes.length > 0}
                      <button
                        type="button"
                        class="ghost"
                        disabled={holesBusy}
                        data-testid="clear-holes"
                        onclick={() => saveHoles([])}
                      >Clear holes</button>
                    {/if}
                  </div>
                  {#if holesError}
                    <p class="error" role="alert" data-testid="holes-error">{holesError}</p>
                  {/if}

                  <h5 title="Turn or straighten the tool's outline">Outline</h5>
                  <div class="fields">
                    <SliderField
                      id="turn"
                      label="Turn"
                      help={PARAM_HINTS.turn}
                      unit="°"
                      value={turnDeg}
                      range={TURN_RANGE}
                      testid="turn"
                      oninput={(v) => (turnDeg = v)}
                    />
                  </div>
                  <button
                    type="button"
                    onclick={turnOutline}
                    disabled={turnBusy || generating}
                    data-testid="apply-turn"
                    title="Turn the tool's outline by the degrees above"
                  >
                    {turnBusy ? 'Turning…' : 'Turn'}
                  </button>
                  <button
                    type="button"
                    onclick={straightenOutline}
                    disabled={turnBusy || generating}
                    data-testid="straighten"
                    title="Turn the outline so its long axis is straight"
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
                </div>
              </details>

              {#if error}
                <p class="error" role="alert">{error}</p>
              {/if}
            </div>

            <div class="drawer-foot">
              <button type="submit" class="primary" disabled={generating || tool.outline.length === 0} data-testid="generate-bin">
                {generating ? 'Generating…' : 'Generate bin'}
              </button>
              {#if tool.outline.length === 0}
                <p class="muted small">Save an outline first.</p>
              {/if}
            </div>
          </form>
        {/if}
                <section class="group" data-testid="labels-group">
            <h5 title="Text on the bin's top face, raised or engraved">Labels</h5>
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
          </section>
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
        </div>

        <div class="split">
          <div class="pane pane-2d" data-testid="layout-pane">
            <div class="fill">
              {#if grid && placements.length > 0}
                <LayoutPlane
                  {grid}
                  {placements}
                  tools={toolMap}
                  {insetMm}
                  {interior}
                  {pocketRings}
                  handlesIn={new Map(
                    tools.map((t) => [t.id, (t.finger_holes ?? []).map((h) => ({ x: h.x, y: h.y }))]),
                  )}
                  {snapStep}
                  busy={generating}
                  {channels}
                  {labels}
                  onlabel={(next) => void setLabels(next)}
                  onplace={place}
                  onnudge={nudge}
                  onremove={removePlaced}
                  onchannel={moveChannel}
                  onremovechannel={(i) => void removeChannel(i)}
                />
              {:else}
                <p class="muted placeholder">Generate a bin to lay out its pocket.</p>
              {/if}
            </div>
            <BinPlanePill
              bind:snapStep
              helpOpen={pillHelp}
              busy={generating}
              canAdd={!!grid}
              canRecenter={placements.length > 0}
              onchannel={() => void addChannel()}
              onrecenter={() => void fit()}
              ontogglehelp={() => (pillHelp = !pillHelp)}
            />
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
  .drawer-form {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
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
  .tools-group ul {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }
  .tools-group li button {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    text-align: left;
    font-size: var(--text-sm);
    padding: 0.3rem 0.55rem;
  }
  /* The tool's own trace beside its name: a small square the outline fits inside. */
  .tool-thumb {
    flex: 0 0 36px;
    width: 36px;
    height: 36px;
    display: block;
  }
  .tool-name {
    flex: 1 1 auto;
    min-width: 0;
  }
  .tools-group li button.active {
    border-color: var(--accent);
  }
  .sec {
    border-top: 1px solid var(--line);
    padding: var(--space-3) 0 var(--space-2);
  }
  .sec summary {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    cursor: pointer;
    list-style: none;
  }
  .sec summary::-webkit-details-marker {
    display: none;
  }
  .sec summary::before {
    content: '▸';
    color: var(--muted);
    font-size: var(--text-xs);
  }
  .sec[open] summary::before {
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
  .btn-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .btn-row button {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
  }
  /* The tool's own trace inside its add button, the same trace the Tools list draws. */
  .btn-thumb {
    flex: 0 0 20px;
    width: 20px;
    height: 20px;
    display: block;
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
  /* A hole or channel row: one compact wrapping card of labelled fields. */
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
  .drawer-foot {
    border-top: 1px solid var(--line);
    padding: var(--space-3) var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .drawer-foot button {
    width: 100%;
    font-size: var(--text-sm);
  }
  .primary:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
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
</style>

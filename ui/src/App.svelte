<script lang="ts">
  import {
    correctedPreviewUrl,
    createTool,
    deleteBin,
    listBins,
    emptyTrash,
    generateBinForTool,
    putToolPhoto,
    setThicknessProfile,
    listTools,
    listTrashed,
    newVersion,
    maskPreviewUrl,
    purgeTool,
    renameTool,
    restoreTool,
    trashTool,
    saveTraceOutline,
    setTraceReference,
    setTraceSheet,
    smoothTrace,
    tracePhoto,
    uploadTrace,
    type SavedBin,
    type Point,
    type Tool,
    type TraceSession,
    type Traced,
    type Uploaded,
  } from './lib/api';
  import {
    flushBinWrites,
    startFromNewBin,
    startFromSavedBin,
    type BinStart,
  } from './lib/binTools';
  import { largestOutline } from './lib/trace';
  import { outlineBox } from './lib/outline';
  import { latestVersions, nextToolName, versionsOf } from './lib/home';
  import { depthFrom, type ToolShots } from './lib/sideProfile';
  import { fromPhotos } from './lib/section';
  import HomeStep from './components/HomeStep.svelte';
  import ToolStep from './components/ToolStep.svelte';
  import TraceStep from './components/TraceStep.svelte';
  import BinStep from './components/BinStep.svelte';
  import FoamStep from './components/FoamStep.svelte';
  import TrayStep from './components/TrayStep.svelte';
  import ThemeToggle from './components/ThemeToggle.svelte';
  import {
    backFrom,
    backLabel,
    backTargetFor,
    pushTrail,
    stopLabel,
    viewStops,
    type Trail,
  } from './lib/nav';

  /** The single page's views: the library, a tool, the trace workbench, the bin. */
  type Step = 'home' | 'tool' | 'trace' | 'bin' | 'foam' | 'tray';

  let tools = $state<Tool[]>([]);
  /** The tools waiting in the trash: hidden from the library, restorable until emptied. */
  let trashed = $state<Tool[]>([]);
  let selectedId = $state<number | null>(null);
  let bins = $state<SavedBin[]>([]);
  /** How the active keyed bin session opens or resumes. Null waits for an entry. */
  let binStart = $state<BinStart | null>(null);
  /** Monotonic bin-entry counter so a previous bin's late save cannot clobber the active session. */
  let binSession = $state(0);
  /** The tools chosen in the library for a foam sheet or a tray. */
  let chosen = $state<number[]>([]);
  let libraryError = $state<string | null>(null);

  // The workflow: one upload, its scale, its trace and the tool it becomes.
  let step = $state<Step>('home');
  // The views left behind, oldest first: what the header's ← Back walks back through.
  let trail = $state<Trail>([]);
  let uploaded = $state<Uploaded | null>(null);
  let session = $state<TraceSession | null>(null);
  let photoUrl = $state<string | null>(null);
  let shots = $state.raw<ToolShots>({ files: {} });
  /** The tool whose details are open. */
  let viewingId = $state<number | null>(null);
  const viewing = $derived(tools.find((t) => t.id === viewingId) ?? null);
  /** The version being retraced: what is made next is its newer version. */
  let versionOf = $state<Tool | null>(null);
  let correctedRev = $state(0);
  let maskRev = $state(0);
  let traced = $state<Traced | null>(null);
  let picked = $state<number | null>(null);
  // The trace model, and how long the last trace took (the API does not report it).
  // The model is a preference of this browser.
  let model = $state(localStorage.getItem('sporvaerk-model') ?? 'birefnet-v2');
  // The outline smoothing level the traced ring is drawn (and cut) at; the backend's default
  // until the trace answers its own.
  let smoothLevel = $state(0.5);
  let smoothing = $state(false);
  // Whether the traced outline is enforced mirror-symmetric (a symmetric tool like pliers).
  let symmetrize = $state(false);
  let traceMs = $state<number | null>(null);

  let busy = $state(false);
  let tracing = $state(false);
  let photoError = $state<string | null>(null);
  let traceError = $state<string | null>(null);

  /** The library and, marked, what has left it: a saved bin goes on using those. */
  const held = $derived([...tools, ...trashed.map((t) => ({ ...t, trashed: true }))]);
  let selected = $derived(held.find((t) => t.id === selectedId) ?? null);
  // The header's navigation: where ← Back goes and which Home · Trace · Bin stops exist.
  const stops = $derived(viewStops(step, uploaded !== null, selectedId !== null));
  const backTo = $derived(backTargetFor(step, trail));

  const correctedUrl = $derived(
    session && session.mm_per_px != null
      ? correctedPreviewUrl(session.id, correctedRev)
      : null,
  );

  // The mask overlay exists only once the trace answered its URL.
  const maskUrl = $derived(
    traced && session && traced.mask_url ? maskPreviewUrl(session.id, maskRev) : null,
  );

  async function refresh() {
    try {
      await flushBinWrites();
      const [live, dead, stored] = await Promise.all([listTools(), listTrashed(), listBins()]);
      tools = live;
      trashed = dead;
      bins = stored;
      libraryError = null;
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  /** Move a tool to the trash. A trashed tool is no longer the selection. */
  async function ontrash(id: number) {
    try {
      await trashTool(id);
      if (selectedId === id) {
        binSession += 1;
        selectedId = null;
        binStart = null;
      }
      await refresh();
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  async function onrestore(id: number) {
    try {
      await restoreTool(id);
      await refresh();
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  /** Rename a tool; the answer is the whole tool, so the library and the aside follow. */
  async function onrename(id: number, name: string) {
    try {
      await renameTool(id, name);
      // every version took the name
      await refresh();
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  async function onpurge(id: number) {
    try {
      await purgeTool(id);
      await refresh();
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  async function onemptied() {
    try {
      await emptyTrash();
      await refresh();
      if (selectedId !== null && !tools.some((t) => t.id === selectedId)) {
        binSession += 1;
        selectedId = null;
        binStart = null;
      }
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  // On start and on every return home: the bin view saves bins the library lists.
  $effect(() => {
    if (step === 'home') void refresh();
  });

  /** A tool opens on its own details; a bin is opened from the bins. */
  function openTool(id: number) {
    viewingId = id;
    navigate('tool');
  }

  /** An old version comes back as a copy, the newest: the ones bins use stay as they are. */
  async function restoreVersion(tool: Tool) {
    try {
      const copy = await newVersion(tool.id);
      upsert(copy);
      viewingId = copy.id;
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  /** Trace a tool's kept photo again, as a new session: the tool itself stays as it is. */
  async function retrace(tool: Tool) {
    try {
      const res = await fetch(`/api/traces/${tool.trace_id}/photo`);
      if (!res.ok) throw new Error('the photo of this tool is gone; upload it again');
      const blob = await res.blob();
      await onfile(new File([blob], tool.name, { type: blob.type }));
      // the upload's own error shows on the home page only
      if (photoError) throw new Error(photoError);
      versionOf = tool;
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  function openBin(bin: SavedBin) {
    const entry = startFromSavedBin(bin, held);
    if (!entry) return;
    binSession += 1;
    binStart = entry;
    selectedId = entry.toolId;
    navigate('bin');
  }

  function newBin(ids: number[]) {
    const entry = startFromNewBin(ids, tools);
    if (!entry) return;
    binSession += 1;
    binStart = entry;
    selectedId = entry.activeId;
    navigate('bin');
  }

  async function ondeletebin(id: number) {
    try {
      await flushBinWrites();
      await deleteBin(id);
      if (binStart?.kind === 'saved' && binStart.binId === id) {
        binSession += 1;
        binStart = selectedId !== null ? { kind: 'new', toolIds: [], activeId: selectedId } : null;
      }
      await refresh();
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  function bindBinEntry(session: number) {
    return (next: BinStart) => {
      if (binSession === session) binStart = next;
    };
  }

  function upsert(tool: Tool) {
    // a new version of a tool in the trash stays in the trash with it
    const gone = trashed.some((t) => (t.family ?? t.id) === (tool.family ?? tool.id));
    const list = gone ? trashed : tools;
    const i = list.findIndex((t) => t.id === tool.id);
    if (i >= 0) list[i] = tool;
    else if (gone) trashed = [...trashed, tool];
    else tools = [...tools, tool];
  }

  /** Move to a view and remember the one left behind (home clears the trail). */
  function navigate(to: Step) {
    trail = pushTrail(trail, step, to);
    step = to;
  }

  /** ← Back: the last view left behind, or home when nothing is behind this one. */
  function goBack() {
    const back = backFrom(trail);
    if (back) {
      step = back.to;
      trail = back.rest;
      return;
    }
    if (step !== 'home') {
      step = 'home';
      trail = [];
    }
  }

  /** The header brand: the home library, keeping a photo in play recoverable from there. */
  function goHome() {
    navigate('home');
  }

  function setActiveTool(id: number) {
    selectedId = id;
  }

  /**
   * One drop of a photo uploads it and opens the trace step with the detected corners seeded.
   * Nothing is scaled or traced until the user confirms the paper corners (or the caliper
   * measure) on that step.
   */
  async function onfile(file: File) {
    busy = true;
    photoError = null;
    traceError = null;
    try {
      if (photoUrl) URL.revokeObjectURL(photoUrl);
      const res = await uploadTrace(file);
      uploaded = res;
      shots = { files: {} };
      versionOf = null;
      session = res.trace;
      photoUrl = URL.createObjectURL(file);
      correctedRev += 1;
      traced = null;
      picked = null;
      traceMs = null;
      navigate('trace');
    } catch (e) {
      photoError = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  /** The trace itself, shared by the auto path and the trace step's button. */
  async function runTrace(id: number, modelId: string) {
    tracing = true;
    traceError = null;
    const started = performance.now();
    try {
      const res = await tracePhoto(id, modelId, smoothLevel, symmetrize);
      traced = res;
      smoothLevel = res.level ?? smoothLevel;
      symmetrize = res.symmetrize ?? symmetrize;
      // The largest candidate is the tool, not the speck beside it.
      picked = largestOutline(res.outlines);
      traceMs = performance.now() - started;
      maskRev += 1;
    } catch (e) {
      traceError = e instanceof Error ? e.message : String(e);
      traced = null;
      picked = null;
      traceMs = null;
    } finally {
      tracing = false;
    }
  }

  async function onsheet(corners: [number, number][], paper: string) {
    if (!session) return;
    busy = true;
    traceError = null;
    try {
      session = await setTraceSheet(session.id, corners, paper);
      correctedRev += 1;
      traced = null;
      picked = null;
      traceMs = null;
    } catch (e) {
      traceError = e instanceof Error ? e.message : String(e);
      busy = false;
      return;
    }
    busy = false;
  }

  async function onreference(start: [number, number], end: [number, number], lengthMm: number) {
    if (!session) return;
    busy = true;
    traceError = null;
    try {
      session = await setTraceReference(session.id, start, end, lengthMm);
      correctedRev += 1;
      traced = null;
      picked = null;
      traceMs = null;
    } catch (e) {
      traceError = e instanceof Error ? e.message : String(e);
      busy = false;
      return;
    }
    busy = false;
  }

  async function ontrace(modelId: string) {
    if (!session) return;
    await runTrace(session.id, modelId);
  }

  async function onsmooth(level: number, sym: boolean = symmetrize) {
    if (!session || !traced) return;
    smoothing = true;
    traceError = null;
    try {
      traced = await smoothTrace(session.id, { level, symmetrize: sym });
      smoothLevel = traced.level ?? level;
      symmetrize = traced.symmetrize ?? sym;
      picked = largestOutline(traced.outlines);
    } catch (e) {
      traceError = e instanceof Error ? e.message : String(e);
      // the flag did not take: put the checkbox back where the session left it
      symmetrize = traced.symmetrize ?? false;
    } finally {
      smoothing = false;
    }
  }

  async function onsymmetry(on: boolean) {
    symmetrize = on;
    await onsmooth(smoothLevel, on);
  }

  // A hand-edited ring from the trace step: store it on the session and show it as the picked
  // candidate, so the tool created next cuts exactly this ring.
  async function onoutline(points: Point[]): Promise<boolean> {
    if (!session || !traced) return false;
    const at = picked;
    if (at === null) return false;
    // A retrace or re-smooth replaces `traced` while the save is in flight: the answer
    // belongs to a ring that no longer exists, so drop it.
    const base = traced;
    traceError = null;
    try {
      const saved = await saveTraceOutline(session.id, points);
      if (traced !== base) return false;
      const box = outlineBox(points);
      traced = {
        ...traced,
        outlines: traced.outlines.map((o, i) =>
          i === at ? { ...o, points, width_mm: box.width, height_mm: box.height } : o,
        ),
      };
      session = { ...session, outline: saved.outline };
      return true;
    } catch (e) {
      traceError = e instanceof Error ? e.message : String(e);
      return false;
    }
  }

  /** The extra photos go with the new tool, and the traced ones shape its pocket floor before
   *  the bin is built. A failure here keeps the tool. */
  async function saveShots(tool: Tool, outline: Point[]) {
    try {
      const p = depthFrom(shots, outline);
      const traced = p ? fromPhotos(shots, outline, true) : undefined;
      // as traced unless the user picked otherwise
      const own = shots.section ?? traced;
      if (p || own) {
        const shape = { under: p?.under ?? [], cross: p?.cross ?? [], length: own?.length, width: own?.width, traced };
        const axis = own?.deg ?? p!.axisDeg;
        const step = tool.profile_step_mm ?? 0.1;
        upsert((await setThicknessProfile(tool.id, p?.stations ?? [], step, axis, shape)).tool);
      }
      for (const [view, file] of Object.entries(shots.files)) {
        await putToolPhoto(tool.id, view, file);
      }
    } catch (e) {
      libraryError = `The extra photos were not all saved: ${e instanceof Error ? e.message : e}`;
    }
  }

  /** The workbench's one primary button: store the traced ring as a tool, build its bin and
   *  open the bin view on the result. A name and a thickness are optional; no create step. */
  async function generateFromTrace(name: string, thicknessMm: number | null) {
    if (busy || tracing || smoothing || !traced || picked === null) return;
    const outline = traced.outlines[picked];
    if (!outline) return;
    busy = true;
    photoError = null;
    binSession += 1;
    binStart = null;
    try {
      // The traced outline is already the smoothed ring the user calibrated: the pocket must
      // cut it as drawn, so the tool keeps its vertices.
      const called = name || versionOf?.name || nextToolName(tools);
      const tool = await createTool(called, thicknessMm, outline.points, false, {
        trace_id: session?.id,
        version_of: versionOf?.id,
      });
      upsert(tool);
      selectedId = tool.id;
      await saveShots(tool, outline.points);
      // Build the bin with the backend's defaults straight away, so the 3D view is the first
      // thing the step shows and saves without further input.
      try {
        const bin = await generateBinForTool(tool.id);
        binStart = { kind: 'traced', toolId: tool.id, bin };
      } catch (e) {
        photoError = e instanceof Error ? e.message : String(e);
        binStart = { kind: 'new', toolIds: [tool.id], activeId: tool.id };
      }
      navigate('bin');
    } catch (e) {
      photoError = e instanceof Error ? e.message : String(e);
      binStart = selectedId !== null ? { kind: 'new', toolIds: [], activeId: selectedId } : null;
      navigate('bin');
    } finally {
      busy = false;
    }
  }

</script>

{#if step === 'home'}
  <HomeStep
    {tools}
    {trashed}
    busy={busy}
    error={photoError}
    hasTrace={uploaded !== null}
    onfile={onfile}
    onopen={openTool}
    {ontrash}
    {onrestore}
    {onpurge}
    {onemptied}
    {onrename}
    onresume={() => navigate('trace')}
    onfoam={(ids) => {
      chosen = ids;
      navigate('foam');
    }}
    ontray={(ids) => {
      chosen = ids;
      navigate('tray');
    }}
    {bins}
    onopenbin={openBin}
    {ondeletebin}
    onnewbin={newBin}
  />
{:else}
  <header>
    <button class="brand" onclick={goHome} data-testid="brand-home" title="Home library">
      <span class="mark" aria-hidden="true">◈</span>
      <h1>sporvaerk</h1>
    </button>
    <span class="muted tagline">tool storage pipeline</span>
    {#if backTo}
      <button class="back" onclick={goBack} data-testid="nav-back" title="Go back">
        {backLabel(backTo)}
      </button>
    {/if}
    {#if stops.length > 0}
      <nav class="stops" aria-label="Views" data-testid="nav-stops">
        {#each stops as stop (stop)}
          {#if stop === step}
            <span class="stop current" aria-current="page" data-testid="nav-stop-{stop}"
              >{stopLabel(stop)}</span
            >
          {:else}
            <button class="stop" onclick={() => navigate(stop)} data-testid="nav-stop-{stop}"
              >{stopLabel(stop)}</button
            >
          {/if}
        {/each}
      </nav>
    {/if}
    <ThemeToggle />
  </header>

  {#if libraryError}
    <p class="error" role="alert">{libraryError}</p>
  {/if}

  <main class={step === 'bin' ? 'with-drawer' : ''}>
    <div class="stack">
      {#if step === 'tool' && viewing}
        {#key viewing.id}
          <ToolStep
            tool={viewing}
            versions={versionsOf(tools, viewing)}
            {busy}
            onretrace={retrace}
            onview={(id) => (viewingId = id)}
            onrestore={restoreVersion}
            onsaved={upsert}
          />
        {/key}
      {:else if step === 'foam'}
        <FoamStep tools={latestVersions(tools)} {busy} {chosen} />
      {:else if step === 'tray'}
        <TrayStep tools={latestVersions(tools)} {busy} {chosen} />
      {:else if step === 'trace'}
        <TraceStep
          {uploaded}
          {session}
          {photoUrl}
          {correctedUrl}
          {maskUrl}
          {traced}
          {picked}
          {busy}
          {tracing}
          {traceMs}
          {model}
          level={smoothLevel}
          {symmetrize}
          {smoothing}
          error={traceError}
          {onsheet}
          {onreference}
          {ontrace}
          onpick={(i) => (picked = i)}
          onmodel={(m) => ((model = m), localStorage.setItem('sporvaerk-model', m))}
          onsmooth={onsmooth}
          onsymmetry={onsymmetry}
          {onoutline}
          {shots}
          suggestedName={versionOf?.name}
          onshots={(change) => (shots = change(shots))}
          oncontinue={generateFromTrace}
        />
      {:else}
        {#key binSession}
          <BinStep
            tool={selected}
            tools={held}
            {busy}
            start={binStart}
            onentry={bindBinEntry(binSession)}
            onupdated={upsert}
            onselect={setActiveTool}
          />
        {/key}
      {/if}
    </div>
  </main>
{/if}

<style>
  header {
    display: flex;
    align-items: baseline;
    gap: 0.75rem;
    padding: 0.75rem 1rem 0.25rem;
  }
  h1 {
    font-size: 1.05rem;
    margin: 0;
  }
  .brand {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    background: none;
    border: none;
    padding: 0;
    cursor: pointer;
    color: var(--text);
  }
  .mark {
    color: var(--accent);
  }
  .muted {
    color: var(--muted);
  }
  .error {
    color: var(--danger);
    margin: 0.75rem 1rem 0;
  }
  .back {
    margin-left: 0.75rem;
    font-size: 0.85rem;
    padding: 0.25rem 0.6rem;
  }
  .stops {
    margin-left: auto;
    display: flex;
    align-items: baseline;
    gap: 0.45rem;
    font-size: 0.85rem;
  }
  .stop {
    background: none;
    border: none;
    padding: 0.15rem 0.25rem;
    color: var(--muted);
    cursor: pointer;
  }
  .stop.current {
    color: var(--text);
    font-weight: 600;
    cursor: default;
  }
  .stops .stop + .stop::before {
    content: '·';
    color: var(--dim);
    margin-right: 0.45rem;
  }
  main {
    display: grid;
    grid-template-columns: 1fr;
    gap: 1rem;
    padding: 1rem;
    align-items: start;
  }
  main.with-drawer {
    grid-template-columns: minmax(0, 1fr);
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    min-width: 0;
  }
  /* A phone: the stops become a bottom bar within thumb's reach. */
  @media (max-width: 800px) {
    .tagline {
      display: none;
    }
    .back {
      margin-left: auto;
    }
    .stops {
      position: fixed;
      inset: auto 0 0;
      z-index: 5;
      justify-content: space-around;
      padding: 0.6rem 0.45rem calc(0.6rem + env(safe-area-inset-bottom));
      background: var(--panel);
      border-top: 1px solid var(--line);
    }
    .stops .stop + .stop::before {
      content: none;
    }
    main {
      padding-bottom: 4rem;
    }
  }
</style>

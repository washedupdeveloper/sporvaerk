<script lang="ts">
  import { correctedPreviewUrl, maskPreviewUrl, setThicknessProfile, type Tool } from '../lib/api';
  import { fromTool, type Section } from '../lib/section';
  import SectionEditor from './SectionEditor.svelte';
  import { outlineBox } from '../lib/outline';
  import ToolThumb from './ToolThumb.svelte';

  /** One tool's own page: what was traced and the outline it cuts. No bin is opened here; an
   *  updated version starts from the trace step. */
  let {
    tool,
    versions,
    busy,
    onretrace,
    onview,
    onrestore,
    onsaved,
  }: {
    tool: Tool;
    /** Every version of this tool, oldest first. */
    versions: Tool[];
    busy: boolean;
    onretrace: (tool: Tool) => void;
    onview: (id: number) => void;
    onrestore: (tool: Tool) => void;
    onsaved: (tool: Tool) => void;
  } = $props();

  let sectionOpen = $state(false);
  /** The user's unsaved cross sections; null shows what the tool holds. */
  let draft = $state.raw<Section | null>(null);
  let note = $state('');
  const stored = $derived(fromTool(tool));
  /** Sections of the user's own are kept, not just the ones as traced. */
  const tuned = $derived.by(() => {
    const { length = [], width = [], traced } = tool.profile_shape ?? {};
    return length.length > 0 && JSON.stringify([length, width]) !== JSON.stringify([traced?.length, traced?.width]);
  });
  const smooth = $derived(
    fromTool({ ...tool, profile_shape: tool.profile_shape && { ...tool.profile_shape, length: [], width: [] } }),
  );

  /** Keep the sections on the tool; with none, drop back to the ones as traced. */
  async function saveSections(own: Section | null) {
    const { under = [], cross = [], traced } = tool.profile_shape ?? {};
    const shape = { under, cross, traced };
    const kept = own ?? traced;
    try {
      const res = await setThicknessProfile(
        tool.id,
        tool.stations,
        tool.profile_step_mm ?? 0.1,
        kept?.deg ?? tool.profile_axis_deg ?? stored.deg,
        { ...shape, length: kept?.length, width: kept?.width },
      );
      draft = null;
      note = 'Saved. Bins with this tool use it the next time they are built.';
      onsaved(res.tool);
    } catch (e) {
      note = e instanceof Error ? e.message : String(e);
    }
  }

  const size = $derived(outlineBox(tool.outline));
  /** The trace's pictures failed to load: the session is gone. */
  let gone = $state(false);
  const traced = $derived(tool.trace_id != null && !gone);
</script>

<section class="tool" data-testid="tool-page">
  <h2>{tool.name}</h2>
  <p class="meta">
    {size.width.toFixed(1)} × {size.height.toFixed(1)} mm · {tool.outline.length} points ·
    {tool.thickness_mm === null ? 'no thickness set' : `${tool.thickness_mm} mm thick`}
    {#if tool.stations.length > 0}· thickness profile{/if}
    {#if tool.finger_holes.length > 0}· with notches{/if}
  </p>
  {#if versions.length > 1}
    <div class="versions" data-testid="tool-versions">
      {#each versions as v (v.id)}
        <button type="button" class={{ primary: v.id === tool.id }} aria-pressed={v.id === tool.id} onclick={() => onview(v.id)}>
          v{v.version}{v === versions.at(-1) ? ' (latest)' : ''}
        </button>
      {/each}
      {#if tool.id !== versions.at(-1)?.id}
        <button type="button" data-testid="version-restore" onclick={() => onrestore(tool)}>Restore this version</button>
      {/if}
    </div>
  {/if}
  <div class="panes">
    {#if traced}
      <figure>
        <div class="photo">
          <img src={correctedPreviewUrl(tool.trace_id!, 0)} alt="Traced photo of {tool.name}" onerror={() => (gone = true)} />
          <img class="mask" src={maskPreviewUrl(tool.trace_id!, 0)} alt="" />
        </div>
        <figcaption>Tracing</figcaption>
      </figure>
    {/if}
    <figure>
      <div class="outline"><ToolThumb points={tool.outline} /></div>
      <figcaption>Outline</figcaption>
    </figure>
  </div>
  <details class="section" data-testid="tool-section" bind:open={sectionOpen}>
    <summary>Cross section (+)</summary>
    {#if sectionOpen}
      <SectionEditor
        outline={tool.outline}
        guess={stored}
        {smooth}
        traced={tool.profile_shape?.traced ?? undefined}
        value={draft}
        onchange={(next) => ((draft = next), (note = ''))}
      />
      <div class="section-save">
        <button type="button" class="primary" disabled={!draft} onclick={() => saveSections(draft)} data-testid="tool-section-save">
          Save cross section
        </button>
        {#if tuned}
          <button type="button" class="ghost" onclick={() => saveSections(null)} data-testid="tool-section-clear">
            Remove my changes
          </button>
        {/if}
        {#if note}<span class="meta" role="status">{note}</span>{/if}
      </div>
    {/if}
  </details>
  {#if traced}
    <button type="button" class="primary" disabled={busy} onclick={() => onretrace(tool)} data-testid="tool-retrace">
      {busy ? 'Working…' : 'Make an updated version'}
    </button>
    <p class="meta">Traces the same photo again and saves it as a new version.</p>
  {:else}
    <p class="meta">No photo is kept for this tool. Upload its photo again to trace a new version.</p>
  {/if}
</section>

<style>
  .tool {
    padding: 0.75rem 1rem;
  }
  .section {
    max-width: 32rem;
    margin-bottom: var(--space-3, 0.75rem);
  }
  .section summary {
    cursor: pointer;
    color: var(--accent);
  }
  .section-save {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-top: 0.5rem;
  }
  h2 {
    font-size: 1.1rem;
    margin: 0;
  }
  .meta {
    color: var(--muted);
    font-size: var(--text-sm);
  }
  .versions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
    margin-bottom: 0.75rem;
  }
  .panes {
    display: flex;
    flex-wrap: wrap;
    gap: 1rem;
    margin-bottom: 0.75rem;
  }
  figure {
    flex: 1 1 20rem;
    margin: 0;
  }
  .photo {
    position: relative;
  }
  .photo img {
    display: block;
    width: 100%;
  }
  .photo .mask {
    position: absolute;
    inset: 0;
    opacity: 0.45;
  }
  .outline {
    height: 20rem;
  }
  figcaption {
    color: var(--muted);
    font-size: var(--text-xs);
  }
</style>

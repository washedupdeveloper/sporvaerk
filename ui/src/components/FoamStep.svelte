<script lang="ts">
  import { untrack } from 'svelte';
  import { foamFile, foamSheet, type FoamBody, type FoamManifest, type Tool } from '../lib/api';

  let {
    tools,
    busy = false,
    chosen = [],
  }: {
    tools: Tool[];
    busy?: boolean;
    /** The tools picked in the library, ticked from the start. */
    chosen?: number[];
  } = $props();

  let drawerW = $state(500);
  let drawerH = $state(400);
  let foamMm = $state(30);
  let clearance = $state(0.4);
  let web = $state(5);
  let picking = $state<number[]>(untrack(() => [...chosen]));
  let sheet = $state<FoamManifest | null>(null);
  let error = $state<string | null>(null);
  let working = $state(false);
  let dxfUrl = $state<string | null>(null);
  let svgUrl = $state<string | null>(null);

  const body = (): FoamBody => ({
    drawer_w: drawerW,
    drawer_h: drawerH,
    foam_mm: foamMm,
    clearance_mm: clearance,
    web_mm: web,
    tool_ids: picking,
  });

  function forgetFiles() {
    if (dxfUrl) URL.revokeObjectURL(dxfUrl);
    if (svgUrl) URL.revokeObjectURL(svgUrl);
    dxfUrl = null;
    svgUrl = null;
    sheet = null;
  }

  async function generate() {
    if (working || busy) return;
    working = true;
    error = null;
    forgetFiles();
    try {
      const m = await foamSheet(body());
      const [dxf, svg] = await Promise.all([foamFile('dxf', body()), foamFile('svg', body())]);
      sheet = m;
      dxfUrl = dxf;
      svgUrl = svg;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      working = false;
    }
  }

  function togglePick(id: number) {
    picking = picking.includes(id) ? picking.filter((x) => x !== id) : [...picking, id];
    forgetFiles();
  }
</script>

<section class="foam" data-testid="foam-step">
  <h2>Drawer foam cut sheet</h2>
  <p class="muted">
    Shelf-pack the traced tools onto a 1:1 foam panel for a measured drawer. The SVG carries a
    100 mm and a 3 in ruler — print it at 100 %.
  </p>

  <!-- a changed setting drops the files made with the old one -->
  <div class="fields" oninput={forgetFiles}>
    <label>
      Drawer width (mm)
      <input type="number" min="1" step="1" bind:value={drawerW} data-testid="foam-drawer-w" />
    </label>
    <label>
      Drawer height (mm)
      <input type="number" min="1" step="1" bind:value={drawerH} data-testid="foam-drawer-h" />
    </label>
    <label>
      Foam thickness (mm)
      <input type="number" min="1" step="1" bind:value={foamMm} data-testid="foam-thickness" />
    </label>
    <details class="adv">
      <summary class="advanced">Advanced</summary>
      <label>
        Fit clearance (mm)
        <input type="number" min="0" step="0.1" bind:value={clearance} data-testid="foam-clearance" />
      </label>
      <label>
        Minimum web (mm)
        <input type="number" min="0" step="0.5" bind:value={web} data-testid="foam-web" />
      </label>
    </details>
  </div>

  <fieldset class="pick">
    <legend>Tools to place {picking.length > 0 ? `(${picking.length})` : '(all)'}</legend>
    {#each tools as t (t.id)}
      <label class="pick-row">
        <input
          type="checkbox"
          checked={picking.includes(t.id)}
          onchange={() => togglePick(t.id)}
          data-testid="foam-pick-{t.id}"
        />
        {t.name}
      </label>
    {/each}
  </fieldset>

  <div class="actions">
    <button onclick={generate} disabled={working || busy} data-testid="foam-generate">
      {working ? 'Planning…' : 'Generate sheet'}
    </button>
    {#if dxfUrl}
      <a href={dxfUrl} download="sheet.dxf" data-testid="foam-download-dxf">Download DXF</a>
    {/if}
    {#if svgUrl}
      <a href={svgUrl} download="sheet.svg" data-testid="foam-download-svg">Download SVG</a>
    {/if}
  </div>

  {#if error}
    <p class="error" role="alert" data-testid="foam-error">{error}</p>
  {/if}

  {#if svgUrl}
    <img class="preview" src={svgUrl} alt="The foam cut sheet" data-testid="foam-preview" />
  {/if}

  {#if sheet}
    <div class="summary" data-testid="foam-summary">
      <p>
        <strong>{sheet.pockets.length}</strong> pocket{sheet.pockets.length === 1 ? '' : 's'} on a
        {sheet.panel.width} × {sheet.panel.height} mm panel (page {sheet.page.width} ×
        {sheet.page.height} mm, {sheet.foam_mm} mm foam).
      </p>
      <ul>
        {#each sheet.pockets as p (p.index)}
          <li data-testid="foam-pocket-{p.index}">
            {p.source} — {p.width.toFixed(1)} × {p.height.toFixed(1)} mm at ({p.x.toFixed(1)},
            {p.y.toFixed(1)}), rotation {p.rotation_deg}°
          </li>
        {/each}
      </ul>
    </div>
  {/if}
</section>

<style>
  .foam {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    padding: 1rem;
    max-width: 60rem;
  }
  .fields {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr));
    gap: 0.75rem;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    font-size: 0.9rem;
  }
  summary {
    cursor: pointer;
    color: var(--muted);
  }
  /* The sheet is drawn in black lines for cutting: on white, and inverted in the dark theme.
     The downloaded files are unchanged. */
  .preview {
    max-width: 100%;
    max-height: 24rem;
    background: #fff;
    filter: invert(0.9) hue-rotate(180deg);
  }
  :global([data-theme='light']) .preview {
    filter: none;
  }
  input[type='number'] {
    padding: 0.4rem;
  }
  .pick {
    border: 1px solid var(--line);
    border-radius: 6px;
    padding: 0.5rem 0.75rem;
  }
  .pick-row {
    flex-direction: row;
    align-items: center;
    gap: 0.5rem;
  }
  .actions {
    display: flex;
    gap: 1rem;
    align-items: center;
  }
  .muted {
    color: var(--muted);
  }
  .error {
    color: var(--danger);
  }
</style>

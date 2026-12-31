<script lang="ts">
  import { untrack } from 'svelte';
  import BinViewer from './BinViewer.svelte';
  import {
    tray2foamFile,
    tray2foamSheet,
    trayBin,
    trayPocketFile,
    trayPocketTexts,
    trayStlFile,
    type TrayBody,
    type TrayManifest,
    type Tool,
  } from '../lib/api';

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

  let toolDepth = $state(12);
  let minFloor = $state(3);
  let clearance = $state(0.4);
  let web = $state(5);
  let margin = $state(2.6);
  let foamMm = $state(30);
  let picking = $state<number[]>(untrack(() => [...chosen]));
  /** The tray's size in cells; left empty the smallest fitting tray is chosen. */
  let cells = $state<(number | null)[]>([null, null]);
  let manifest = $state<TrayManifest | null>(null);
  let error = $state<string | null>(null);
  let working = $state(false);
  let stlUrl = $state<string | null>(null);
  let pocketUrls = $state<{ name: string; url: string }[]>([]);
  let foamDxf = $state<string | null>(null);
  let foamSvg = $state<string | null>(null);
  let foamNote = $state<string | null>(null);

  const body = (): TrayBody => ({
    tool_ids: picking,
    tool_depth_mm: toolDepth,
    min_floor_mm: minFloor,
    clearance_mm: clearance,
    web_mm: web,
    margin_mm: margin,
    cells: cells[0] && cells[1] ? [cells[0], cells[1]] : undefined,
  });

  function forget() {
    if (stlUrl) URL.revokeObjectURL(stlUrl);
    for (const p of pocketUrls) URL.revokeObjectURL(p.url);
    if (foamDxf) URL.revokeObjectURL(foamDxf);
    if (foamSvg) URL.revokeObjectURL(foamSvg);
    stlUrl = null;
    pocketUrls = [];
    foamDxf = null;
    foamSvg = null;
    foamNote = null;
    manifest = null;
  }

  async function planTray() {
    if (working || busy) return;
    working = true;
    error = null;
    forget();
    try {
      const m = await trayBin(body());
      stlUrl = await trayStlFile(body());
      const urls: { name: string; url: string }[] = [];
      for (const p of m.pockets) {
        urls.push({ name: p.svg, url: await trayPocketFile(p.index, body()) });
      }
      manifest = m;
      pocketUrls = urls;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      working = false;
    }
  }

  async function toFoam() {
    if (!manifest || working || busy) return;
    working = true;
    error = null;
    if (foamDxf) URL.revokeObjectURL(foamDxf);
    if (foamSvg) URL.revokeObjectURL(foamSvg);
    foamDxf = null;
    foamSvg = null;
    foamNote = null;
    try {
      const b = body();
      const svgs = await trayPocketTexts(manifest, b);
      const foamBody = { tray_manifest: manifest, pocket_svgs: svgs, foam_mm: foamMm };
      const m = await tray2foamSheet(foamBody);
      foamDxf = await tray2foamFile('dxf', foamBody);
      foamSvg = await tray2foamFile('svg', foamBody);
      const cut = m.cut as { base_mm?: number } | undefined;
      foamNote = cut?.base_mm !== undefined ? `base ${cut.base_mm} mm under the pocket` : null;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      working = false;
    }
  }

  function togglePick(id: number) {
    picking = picking.includes(id) ? picking.filter((x) => x !== id) : [...picking, id];
    forget();
  }
</script>

<section class="tray" data-testid="tray-step">
  <h2>Gridfinity tray</h2>
  <p class="muted">
    Place the traced tools in a printable Gridfinity bin: each outline is buffered by the fit
    clearance, shelf-packed inside the lip margin and cut to the tool depth.
  </p>

  <!-- a changed setting drops the files made with the old one -->
  <div class="fields" oninput={forget}>
    <label>
      Tool depth (mm)
      <input type="number" min="1" step="1" bind:value={toolDepth} data-testid="tray-depth" />
    </label>
    <label>
      Fit clearance (mm)
      <input type="number" min="0" step="0.1" bind:value={clearance} data-testid="tray-clearance" />
    </label>
    <details class="adv">
      <summary class="advanced">Advanced</summary>
      <label>
        Min floor (mm)
        <input type="number" min="0" step="1" bind:value={minFloor} data-testid="tray-floor" />
      </label>
      <label>
        Minimum web (mm)
        <input type="number" min="0" step="0.5" bind:value={web} data-testid="tray-web" />
      </label>
      <label>
        Lip margin (mm)
        <input type="number" min="0" step="0.1" bind:value={margin} data-testid="tray-margin" />
      </label>
      {#each ['wide', 'long'] as side, i (side)}
        <label>
          Cells {side}
          <input type="number" min="1" step="1" bind:value={cells[i]} placeholder="fit" data-testid="tray-cells-{side}" />
        </label>
      {/each}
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
          data-testid="tray-pick-{t.id}"
        />
        {t.name}
      </label>
    {/each}
  </fieldset>

  <div class="actions">
    <button onclick={planTray} disabled={working || busy} data-testid="tray-plan">
      {working ? 'Planning…' : 'Plan tray'}
    </button>
    {#if stlUrl}
      <a href={stlUrl} download="bin.stl" data-testid="tray-download-stl">Download STL</a>
    {/if}
  </div>

  {#if error}
    <p class="error" role="alert" data-testid="tray-error">{error}</p>
  {/if}

  {#if stlUrl}
    <div class="preview"><BinViewer url={stlUrl} /></div>
  {/if}

  {#if manifest}
    <div class="summary" data-testid="tray-summary">
      <p>
        <strong>{manifest.bin.cells[0]} × {manifest.bin.cells[1]}</strong> cells,
        {manifest.bin.height_units} height units ({manifest.bin.outer_mm[0]} ×
        {manifest.bin.outer_mm[1]} × {manifest.bin.height_mm} mm), {manifest.pockets.length}
        pocket{manifest.pockets.length === 1 ? '' : 's'} at {manifest.params.tool_depth_mm} mm deep.
      </p>
      <ul>
        {#each manifest.pockets as p (p.index)}
          <li data-testid="tray-pocket-{p.index}">
            {p.source} — rotation {p.rotation_deg}°, {p.width_mm.toFixed(1)} ×
            {p.height_mm.toFixed(1)} mm at ({p.center_mm[0].toFixed(1)}, {p.center_mm[1].toFixed(1)})
            {#if pocketUrls.find((u) => u.name === p.svg)}
              <a href={pocketUrls.find((u) => u.name === p.svg)?.url} download={p.svg}
                >SVG</a
              >
            {/if}
          </li>
        {/each}
      </ul>
    </div>

    <div class="foam-from-tray">
      <h3>Foam sheet from this tray</h3>
      <label>
        Foam thickness (mm)
        <input type="number" min="1" step="1" bind:value={foamMm} data-testid="tray-foam-mm" />
      </label>
      <div class="actions">
        <button onclick={toFoam} disabled={working || busy} data-testid="tray-to-foam">
          Build foam sheet
        </button>
        {#if foamDxf}
          <a href={foamDxf} download="sheet.dxf" data-testid="tray-foam-dxf">Download DXF</a>
        {/if}
        {#if foamSvg}
          <a href={foamSvg} download="sheet.svg" data-testid="tray-foam-svg">Download SVG</a>
        {/if}
      </div>
      {#if foamNote}
        <p class="muted" data-testid="tray-foam-note">{foamNote}</p>
      {/if}
    </div>
  {/if}
</section>

<style>
  .tray {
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
  .preview {
    height: 24rem;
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

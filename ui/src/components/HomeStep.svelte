<script lang="ts">
  import { tick } from 'svelte';
  import type { SavedBin, Tool } from '../lib/api';
  import { hasOutline, startFromSavedBin } from '../lib/binTools';
  import {
    binLabel,
    cleanName,
    filterTools,
    latestVersions,
    shouldRename,
    toolCardMeta,
    trashLabel,
  } from '../lib/home';
  import BinThumb from './BinThumb.svelte';
  import Icon from './Icon.svelte';
  import ToolThumb from './ToolThumb.svelte';
  import ThemeToggle from './ThemeToggle.svelte';
  import ServerSettings from './ServerSettings.svelte';

  let {
    tools,
    trashed = [],
    bins = [],
    busy,
    error,
    hasTrace = false,
    onfoam,
    ontray,
    onfile,
    onopen,
    ontrash,
    onrestore,
    onpurge,
    onemptied,
    onrename,
    onresume,
    onopenbin,
    ondeletebin,
    onnewbin,
  }: {
    tools: Tool[];
    /** The tools waiting in the trash: recoverable until emptied. */
    trashed?: Tool[];
    /** The stored bins, oldest first. */
    bins?: SavedBin[];
    busy: boolean;
    error: string | null;
    /** A photo in play is still on the trace workbench: offer the way back to it. */
    hasTrace?: boolean;
    /** A way into the drawer foam cut sheet, with any tools already chosen. */
    onfoam?: (ids: number[]) => void;
    /** A way into the Gridfinity tray generator. */
    ontray?: (ids: number[]) => void;
    onfile: (file: File) => void;
    onopen: (id: number) => void;
    ontrash?: (id: number) => void;
    onrestore?: (id: number) => void;
    onpurge?: (id: number) => void;
    onemptied?: () => void;
    onrename?: (id: number, name: string) => void;
    onresume?: () => void;
    onopenbin?: (bin: SavedBin) => void;
    ondeletebin?: (id: number) => void;
    /** A fresh bin holding the chosen tools. */
    onnewbin?: (ids: number[]) => void;
  } = $props();

  let over = $state(false);
  let inputEl = $state<HTMLInputElement | undefined>();
  let query = $state('');
  let sort = $state<'new' | 'old' | 'name'>('new');
  // The library's three lists. Permanent actions ask first.
  let tab = $state<'bins' | 'tools' | 'trash'>('bins');
  let picked = $state<number[]>([]);
  // each tool is listed once, at its newest version; the bins still draw from every version
  const listed = $derived(latestVersions(tools));
  /** What can still be restored: a tool deleted for good is only kept for its bins. */
  const waiting = $derived(trashed.filter((t) => !t.purged));
  const binned = $derived(latestVersions(waiting));
  /** Every tool a saved bin may hold, those out of the library named as such. */
  const onBins = $derived([
    ...tools,
    ...trashed.map((t) => ({ ...t, name: `${t.name} (${t.purged ? 'deleted' : 'in trash'})` })),
  ]);
  const chosen = $derived(picked.filter((id) => listed.some((t) => t.id === id)));
  /** The tool just trashed, while its Undo is offered. */
  let undo = $state<Tool | null>(null);
  let confirmingEmpty = $state(false);
  // One card's name at a time is an editable field: the draft lives here, not on the tool.
  let editingId = $state<number | null>(null);
  let draft = $state('');
  let nameEl = $state<HTMLInputElement | undefined>();

  const visible = $derived.by(() => {
    // the API lists oldest first
    const list = [...filterTools(listed, query)];
    if (sort === 'name') return list.sort((a, b) => a.name.localeCompare(b.name));
    return sort === 'new' ? list.reverse() : list;
  });

  function pick(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (file) onfile(file);
    input.value = '';
  }

  /**
   * One click on a card's name turns it into a field holding the current name, focused and
   * selected. The field sits above the card's open button, so its clicks and keys never open
   * the tool; Enter commits, Escape cancels, and leaving the field commits by the same rule.
   */
  async function startRename(tool: Tool) {
    editingId = tool.id;
    draft = tool.name;
    await tick();
    nameEl?.focus();
    nameEl?.select();
  }

  /** Close the field; post the trimmed name only when it is non-empty and differs from the old one. */
  function commitRename(tool: Tool) {
    if (editingId !== tool.id) return;
    editingId = null;
    if (onrename && shouldRename(tool.name, draft)) {
      onrename(tool.id, cleanName(draft));
    }
  }

  function drop(event: DragEvent) {
    event.preventDefault();
    over = false;
    const file = event.dataTransfer?.files?.[0];
    if (file && file.type.startsWith('image/')) onfile(file);
  }
</script>

<div class="home">
  <header class="bar">
    <div class="brand">
      <span class="mark" aria-hidden="true">◈</span>
      <span class="name">sporvaerk</span>
      <span class="tag">tool storage pipeline</span>
    </div>
    <span class="grow"></span>
    {#if tools.some(hasOutline) && onnewbin}
      <button type="button" class="resume" onclick={() => onnewbin(chosen)} data-testid="home-new-bin">
        New bin
      </button>
    {/if}
    {#if tools.length > 0 && onfoam}
      <button type="button" class="resume" onclick={() => onfoam([])} data-testid="open-foam">
        Foam cut sheet
      </button>
    {/if}
    {#if tools.length > 0 && ontray}
      <button type="button" class="resume" onclick={() => ontray([])} data-testid="open-tray">
        Gridfinity tray
      </button>
    {/if}
    {#if hasTrace && onresume}
      <button type="button" class="resume" onclick={onresume} data-testid="resume-trace">
        ← Return to the trace in play
      </button>
    {/if}
    <ThemeToggle />
  </header>

  <main class="inner">
    <section
      class="uploader {over ? 'over' : ''} {busy ? 'busy' : ''}"
      aria-label="Upload a photo"
      ondragover={(e) => {
        e.preventDefault();
        over = true;
      }}
      ondragleave={() => (over = false)}
      ondrop={drop}
      data-testid="photo-drop"
    >
      <input
        bind:this={inputEl}
        type="file"
        accept="image/*"
        onchange={pick}
        data-testid="photo-input"
        hidden
      />
      <div class="art" aria-hidden="true">
        <svg viewBox="0 0 280 170">
          <defs>
            <linearGradient id="scan" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="var(--accent)" stop-opacity="0" />
              <stop offset="0.5" stop-color="var(--accent)" stop-opacity="0.25" />
              <stop offset="1" stop-color="var(--accent)" stop-opacity="0" />
            </linearGradient>
          </defs>
          <rect width="280" height="170" rx="8" fill="#0f1218" />
          <g transform="rotate(-3,140,88)">
            <rect x="44" y="22" width="192" height="136" rx="2" fill="#e8ebea" />
            <rect x="54" y="32" width="172" height="116" rx="1" fill="none" stroke="#c3c9c6" stroke-width="0.6" stroke-dasharray="2 3" />
          </g>
          <g transform="translate(140,82) scale(0.225) translate(-400,-390)">
            <path
              d="M400 60 L418 150 L440 230 L470 300 L520 330 L545 420 L560 560 L545 700 L505 720 L480 560 L455 420 L430 380 L400 390 L370 380 L345 420 L320 560 L295 720 L255 700 L240 560 L255 420 L280 330 L330 300 L360 230 L382 150 Z"
              fill="#3a4453"
            />
            <path
              d="M400 60 L418 150 L440 230 L470 300 L520 330 L545 420 L560 560 L545 700 L505 720 L480 560 L455 420 L430 380 L400 390 L370 380 L345 420 L320 560 L295 720 L255 700 L240 560 L255 420 L280 330 L330 300 L360 230 L382 150 Z"
              fill="none"
              stroke="var(--accent)"
              stroke-width="18"
              stroke-linejoin="round"
            />
          </g>
          <rect class="scan" x="0" y="56" width="280" height="58" fill="url(#scan)" />
        </svg>
      </div>

      <div class="copy">
        <h1>Drop a photo of your tools</h1>
        <p class="lead">
          Put the tools on a sheet of paper and take a photo straight down. The sheet corners
          are found for you; confirm the scale, then the tool is traced.
        </p>
        <ul class="tips">
          <li>A4, Letter, A3 or Tabloid paper, all four corners in frame</li>
          <li>Tools may cross the paper's edge</li>
          <li>JPG or PNG, top-down</li>
        </ul>
        <div class="actions">
          <button
            type="button"
            class="primary big"
            onclick={() => inputEl?.click()}
            disabled={busy}
            data-testid="upload-button"
          >
            {busy ? 'Working…' : 'Upload photo'}
          </button>
          {#if busy}
            <progress aria-label="Uploading the photo"></progress>
          {/if}
        </div>

        {#if error}
          <p class="error" role="alert">{error}</p>
        {/if}
      </div>
    </section>

    <section class="tools">
      <div class="sec-head" role="tablist">
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'bins'}
          onclick={() => (tab = 'bins')}
          data-testid="tab-bins">Bins ({bins.length})</button
        >
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'tools'}
          onclick={() => (tab = 'tools')}
          data-testid="close-trash">Tools ({listed.length})</button
        >
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'trash'}
          onclick={() => (tab = 'trash')}
          data-testid="open-trash">{trashLabel(binned.length)}</button
        >
        <span class="grow"></span>
        {#if tab === 'trash' && waiting.length > 0 && onemptied}
          {#if confirmingEmpty}
            <span class="confirm-q">Delete all {binned.length} forever?</span>
            <button
              type="button"
              class="danger"
              onclick={() => {
                confirmingEmpty = false;
                onemptied();
              }}
              data-testid="empty-trash-confirm">Delete forever</button
            >
            <button
              type="button"
              onclick={() => (confirmingEmpty = false)}
              data-testid="empty-trash-cancel">Cancel</button
            >
          {:else}
            <button
              type="button"
              class="danger-quiet"
              onclick={() => (confirmingEmpty = true)}
              data-testid="empty-trash">Empty trash</button
            >
          {/if}
        {:else if tab === 'tools' && tools.length > 0}
          <input
            class="search"
            type="search"
            placeholder="Filter by name"
            bind:value={query}
            aria-label="Filter tools by name"
            data-testid="tool-filter"
          />
          <select bind:value={sort} aria-label="Sort tools" data-testid="tool-sort">
            <option value="new">Newest first</option>
            <option value="old">Oldest first</option>
            <option value="name">A–Z</option>
          </select>
        {/if}
      </div>

      {#if undo && trashed.some((t) => t.id === undo?.id)}
        <p class="notice">
          {undo.name} moved to the trash.
          <button
            type="button"
            onclick={() => {
              if (undo) onrestore?.(undo.id);
              undo = null;
            }}
            data-testid="undo-trash">Undo</button
          >
        </p>
      {/if}
      {#if tab === 'tools' && chosen.length > 0}
        <p class="notice">
          {chosen.length} selected
          <button type="button" onclick={() => onnewbin?.(chosen)} data-testid="selection-bin">New bin</button>
          <button type="button" onclick={() => ontray?.(chosen)}>New tray</button>
          <button type="button" onclick={() => onfoam?.(chosen)}>New foam sheet</button>
          <button type="button" onclick={() => (picked = [])}>Clear</button>
        </p>
      {/if}

      {#if tab === 'trash'}
        {#if waiting.length === 0}
          <div class="empty">
            <p>The trash is empty.</p>
          </div>
        {:else}
          <ul class="cards">
            {#each binned as tool (tool.id)}
              <li class="card">
                <div class="card-body trashed">
                  <span class="thumb"><ToolThumb points={tool.outline} /></span>
                  <span class="body">
                    <span class="title">{tool.name}</span>
                    <span class="meta">{toolCardMeta(tool)}</span>
                  </span>
                  <span class="trash-actions">
                    <button
                      type="button"
                      onclick={() => onrestore?.(tool.id)}
                      data-testid="restore-{tool.id}">Restore</button
                    >
                    <button
                      type="button"
                      class="danger-quiet"
                      onclick={() => confirm(`Delete ${tool.name} forever?`) && onpurge?.(tool.id)}
                      data-testid="purge-{tool.id}">Delete forever</button
                    >
                  </span>
                </div>
              </li>
            {/each}
          </ul>
        {/if}
      {:else if tab === 'bins'}
        {#if bins.length === 0}
          <div class="empty">
            <p>No saved bins yet. Upload a photo or press New bin to start one.</p>
          </div>
        {:else}
          <ul class="cards">
            {#each [...bins].reverse() as bin (bin.id)}
              <li class="bin">
                <button type="button" class="card-body bin-open" disabled={!startFromSavedBin(bin, onBins)} onclick={() => onopenbin?.(bin)} data-testid="bin-{bin.id}">
                  <span class="preview"><BinThumb {bin} tools={onBins} /></span>
                  <span class="title">{binLabel(bin, onBins)}</span>
                  <span class="meta">{bin.grid_x}×{bin.grid_y} grid · {bin.height_units} units</span>
                </button>
                <button
                  type="button"
                  class="danger-quiet"
                  onclick={() => confirm(`Delete the bin with ${binLabel(bin, onBins)}?`) && ondeletebin?.(bin.id)}
                  data-testid="delete-bin-{bin.id}">Delete</button
                >
              </li>
            {/each}
          </ul>
        {/if}
      {:else if tools.length === 0}
        <div class="empty">
          <p>No tools yet. Drop a photo above and the first one lands here in a few seconds.</p>
        </div>
      {:else if visible.length === 0}
        <div class="empty">
          <p>Nothing matches “{query}”.</p>
        </div>
      {:else}
        <ul class="cards">
          {#each visible as tool (tool.id)}
            <li class="card">
              <div class="card-body">
                <button
                  type="button"
                  class="card-open"
                  onclick={() => onopen(tool.id)}
                  aria-label="Open {tool.name}"
                  data-testid="tool-card"
                ></button>
                <input
                  type="checkbox"
                  class="pick"
                  bind:group={picked}
                  value={tool.id}
                  aria-label="Select {tool.name}"
                  data-testid="pick-{tool.id}"
                />
                <span class="thumb"><ToolThumb points={tool.outline} /></span>
                <span class="body">
                  {#if editingId === tool.id}
                    <input
                      class="name-input"
                      bind:this={nameEl}
                      bind:value={draft}
                      aria-label="Tool name"
                      data-testid="rename-input-{tool.id}"
                      onkeydown={(e) => {
                        if (e.key === 'Enter') {
                          e.preventDefault();
                          commitRename(tool);
                        } else if (e.key === 'Escape') {
                          e.preventDefault();
                          editingId = null;
                        }
                      }}
                      onblur={() => commitRename(tool)}
                    />
                  {:else}
                    <button
                      type="button"
                      class="card-name"
                      title="Click to rename"
                      onclick={() => startRename(tool)}
                      data-testid="name-{tool.id}">{tool.name}</button
                    >
                  {/if}
                  <span class="meta">{toolCardMeta(tool)}</span>
                </span>
              </div>
              {#if ontrash}
                <button
                  type="button"
                  class="trash"
                  onclick={() => {
                    undo = tool;
                    ontrash(tool.id);
                  }}
                  title="Move {tool.name} to trash"
                  aria-label="Move {tool.name} to trash"
                  data-testid="trash-{tool.id}"><Icon name="trash" size={14} /></button
                >
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    <ServerSettings />
  </main>
</div>

<style>
  .home {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  .bar {
    min-height: 46px;
    gap: 0.4rem;
    flex-wrap: wrap;
    display: flex;
    align-items: center;
    padding: 0 1rem;
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }
  .sec-head [aria-selected='true'] {
    border-color: var(--accent);
    background: var(--accent-muted);
  }
  .notice {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: center;
    margin: 0 0 0.6rem;
  }
  .pick {
    position: absolute;
    top: 0.5rem;
    left: 0.5rem;
    z-index: 4; /* above the card's open button and thumbnail */
    width: 1.1rem;
    height: 1.1rem;
    margin: 0;
    accent-color: var(--accent);
  }
  .bin {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
  }
  .bin > button:last-child {
    align-self: flex-end;
  }
  .bin-open {
    color: var(--text);
    cursor: pointer;
  }
  .preview {
    display: block;
    height: 9rem;
  }
  .resume {
    font-size: 0.82rem;
    padding: 0.25rem 0.6rem;
  }
  .brand {
    display: flex;
    align-items: baseline;
    gap: 0.5rem;
  }
  .mark {
    color: var(--accent);
    font-size: 1rem;
  }
  .name {
    font-weight: 700;
    font-size: 0.95rem;
    letter-spacing: 0.01em;
  }
  .tag {
    color: var(--dim);
    font-size: 0.78rem;
  }
  .inner {
    width: 100%;
    max-width: 860px;
    margin: 0 auto;
    padding: 1.4rem 1rem 3rem;
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }
  .uploader {
    display: grid;
    grid-template-columns: 250px 1fr;
    gap: 1.4rem;
    align-items: center;
    padding: 1.1rem 1.2rem;
    border: 1px solid var(--line-2);
    border-radius: 14px;
    background: linear-gradient(180deg, var(--panel), var(--inset));
    cursor: pointer;
    transition:
      border-color 0.15s ease,
      background 0.15s ease;
  }
  .uploader:hover,
  .uploader.over {
    border-color: var(--accent);
  }
  .uploader.over {
    background: var(--accent-muted);
  }
  .art svg {
    width: 100%;
    height: auto;
    display: block;
    border-radius: 8px;
  }
  .scan {
    animation: scan 3.2s ease-in-out infinite;
  }
  @keyframes scan {
    0%,
    100% {
      transform: translateY(-18px);
      opacity: 0.25;
    }
    50% {
      transform: translateY(18px);
      opacity: 1;
    }
  }
  h1 {
    font-size: 1.15rem;
    margin: 0 0 0.3rem;
  }
  .lead {
    color: var(--muted);
    margin: 0 0 0.7rem;
    max-width: 56ch;
  }
  .tips {
    list-style: none;
    padding: 0;
    margin: 0 0 0.9rem;
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    color: var(--muted);
    font-size: 0.82rem;
  }
  .tips li {
    display: flex;
    gap: 0.45rem;
    align-items: baseline;
  }
  .tips li::before {
    content: '';
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--accent);
    opacity: 0.6;
    flex: none;
  }
  .actions {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    flex-wrap: wrap;
  }
  .primary:not(:disabled) {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-ink);
    font-weight: 600;
  }
  .primary:hover:not(:disabled) {
    background: var(--accent-hover);
  }
  .actions button {
    border-radius: 999px;
    padding: 0.48rem 1.05rem;
  }
  .big {
    padding: 0.52rem 1.25rem;
  }
  .error {
    color: var(--danger);
    margin: 0.5rem 0 0;
  }
  .sec-head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.55rem;
    margin-bottom: 0.65rem;
    white-space: nowrap;
  }
  .sec-head select {
    padding: 0.2rem 0.4rem;
    font-size: 0.78rem;
  }
  .grow {
    flex: 1;
  }
  .search {
    width: 170px;
    padding: 0.28rem 0.5rem;
    font-size: 0.8rem;
  }
  .sec-head button {
    padding: 0.28rem 0.6rem;
    font-size: 0.78rem;
  }
  .cards {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: 0.75rem;
  }
  .card {
    position: relative;
    display: flex;
    border-radius: 12px;
  }
  .card-body {
    position: relative;
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding: 0.55rem;
    text-align: left;
    background: var(--glass);
    border: 1px solid var(--glass-b);
    border-radius: 12px;
  }
  .card-body:hover {
    background: var(--glass-hover);
    border-color: var(--accent);
  }
  /* The card's open target is one transparent button covering the whole card; the content
     layer above it lets clicks through, and the name is the one thing that takes its own. */
  .card-open {
    position: absolute;
    inset: 0;
    z-index: 1;
    padding: 0;
    background: transparent;
    border: none;
    border-radius: 12px;
    cursor: pointer;
  }
  .card-open:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .card-body > .thumb,
  .card-body > .body {
    position: relative;
    z-index: 2;
    pointer-events: none;
  }
  /* The name is its own target: one click edits it instead of opening the bin. */
  .card-name {
    position: relative;
    z-index: 3;
    pointer-events: auto;
    display: block;
    width: 100%;
    padding: 0;
    background: transparent;
    border: none;
    border-radius: 4px;
    text-align: left;
    font: inherit;
    font-weight: 600;
    font-size: 0.84rem;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    cursor: text;
  }
  .card-name:hover,
  .card-name:focus-visible {
    color: var(--accent);
  }
  .name-input {
    position: relative;
    z-index: 3;
    pointer-events: auto;
    width: 100%;
    padding: 0.05rem 0.25rem;
    font-size: 0.84rem;
    font-weight: 600;
    background: var(--inset);
    color: var(--text);
    border: 1px solid var(--accent);
    border-radius: 4px;
  }
  /* The destructive secondary: quiet at rest, --danger on hover and focus, never competing
     with the card's open target. */
  .trash {
    position: absolute;
    top: 0.4rem;
    right: 0.4rem;
    z-index: 4;
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    padding: 0;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 7px;
    color: var(--muted);
    cursor: pointer;
    opacity: 0.75;
  }
  .card:hover .trash,
  .trash:focus-visible {
    opacity: 1;
  }
  .trash:hover,
  .trash:focus-visible {
    color: var(--danger);
    border-color: var(--danger);
    background: rgba(255, 138, 128, 0.1);
  }
  .trash-actions {
    display: flex;
    gap: 0.4rem;
    margin-top: 0.15rem;
  }
  .trash-actions button {
    font-size: 0.76rem;
    padding: 0.22rem 0.55rem;
  }
  .danger,
  .danger-quiet:hover {
    color: var(--danger);
    border-color: var(--danger);
  }
  .confirm-q {
    font-size: 0.78rem;
    color: var(--muted);
  }
  .thumb {
    display: grid;
    place-items: center;
    height: 120px;
    padding: 0.4rem;
    background: var(--inset);
    border-radius: 8px;
    overflow: hidden;
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    min-width: 0;
  }
  .title {
    font-weight: 600;
    font-size: 0.84rem;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .meta {
    font-size: 0.74rem;
    color: var(--dim);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .empty {
    border: 1px dashed var(--line-2);
    border-radius: 12px;
    padding: 1.6rem 1rem;
    text-align: center;
    color: var(--muted);
  }
  .empty p {
    margin: 0;
  }
  @media (max-width: 780px) {
    .uploader {
      grid-template-columns: 1fr;
    }
    .art {
      max-width: 320px;
    }
  }
</style>

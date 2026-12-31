<script lang="ts">
  import type { Tool } from '../lib/api';
  import ToolThumb from './ToolThumb.svelte';

  /** Pick scanned tools from the library to bring into this bin. */
  let {
    tools,
    disabled,
    onimport,
  }: { tools: Tool[]; disabled: boolean; onimport: (ids: number[]) => void } = $props();

  let open = $state(false);
  let query = $state('');
  let picked = $state<number[]>([]);

  const found = $derived(
    tools.filter((t) => t.name.toLowerCase().includes(query.trim().toLowerCase())),
  );
  const chosen = $derived(picked.filter((id) => tools.some((t) => t.id === id)));

  function close() {
    open = false;
    query = '';
    picked = [];
  }

  function submit() {
    const ids = chosen;
    close();
    onimport(ids);
  }
</script>

{#if !open}
  <button type="button" {disabled} onclick={() => (open = true)} data-testid="import-open">
    Import scanned tools ({tools.length})
  </button>
{:else}
  <div class="import" data-testid="import-tools">
    <input type="search" placeholder="Search tools" aria-label="Search tools" bind:value={query} />
    <ul>
      {#each found as t (t.id)}
        <li>
          <label>
            <input type="checkbox" value={t.id} bind:group={picked} />
            <span class="thumb"><ToolThumb points={t.outline} strokePx={1.1} /></span>
            <span class="name">{t.name}</span>
          </label>
        </li>
      {:else}
        <li class="none">No tool by that name.</li>
      {/each}
    </ul>
    <div class="row">
      <button type="button" onclick={close}>Cancel</button>
      <button
        type="button"
        class="primary"
        disabled={disabled || chosen.length === 0}
        onclick={submit}
        data-testid="import-add"
      >
        Add {chosen.length || ''} to bin
      </button>
    </div>
  </div>
{/if}

<style>
  .import {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    padding: 0.4rem;
    border: 1px solid var(--line-2);
    border-radius: var(--radius-sm);
  }
  ul {
    max-height: 14rem;
    overflow-y: auto;
  }
  label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm);
    cursor: pointer;
  }
  .thumb {
    width: 28px;
    height: 28px;
  }
  .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .none {
    color: var(--muted);
    font-size: var(--text-xs);
  }
  .row {
    display: flex;
    justify-content: flex-end;
    gap: 0.4rem;
  }
</style>

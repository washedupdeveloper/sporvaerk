<script lang="ts">
  import type { Snippet } from 'svelte';

  /** A floating pill of controls, centred at the top of the view that owns it. The view
   *  keeps `position: relative`; the pill draws itself only, so another view can render it
   *  as is or pass `class` to restyle it. */
  let {
    label,
    testid = undefined,
    class: cls = '',
    children,
  }: { label: string; testid?: string; class?: string; children?: Snippet } = $props();
</script>

<div class="pill {cls}" role="toolbar" aria-label={label} data-testid={testid}>
  {@render children?.()}
</div>

<style>
  .pill {
    position: absolute;
    top: var(--pill-top, 0.6rem);
    left: 50%;
    transform: translateX(-50%);
    z-index: 5;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    width: max-content;
    max-width: calc(100% - 0.6rem);
    gap: 0.1rem;
    padding: 0.25rem 0.3rem;
    border: 1px solid var(--line-2);
    border-radius: 999px;
    background: var(--elevated);
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.4);
    color: var(--text);
    font-size: var(--text-xs);
  }
</style>

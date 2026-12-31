<script lang="ts">
  import { ariaShortcut, chordLabel } from '../lib/editorTools';
  import Icon from './Icon.svelte';
  import Kbd from './Kbd.svelte';

  /** One button in a pill: an icon, a label (or an accessible name when icon-only), an
   *  optional key badge and a pressed state for a mode. */
  let {
    label,
    icon,
    chord = [],
    pressed = undefined,
    disabled = false,
    iconOnly = false,
    expanded = undefined,
    title = undefined,
    testid = undefined,
    onclick,
  }: {
    label: string;
    icon: string;
    chord?: string[];
    pressed?: boolean;
    disabled?: boolean;
    iconOnly?: boolean;
    expanded?: boolean;
    title?: string;
    testid?: string;
    onclick?: (event: MouseEvent) => void;
  } = $props();

  const hint = $derived(chord.length > 0 ? `${title ?? label} (${chordLabel(chord)})` : (title ?? label));
</script>

<button
  type="button"
  class="pill-btn{pressed === true ? ' active' : ''}{iconOnly ? ' icon-only' : ''}"
  {disabled}
  aria-pressed={pressed}
  aria-keyshortcuts={ariaShortcut(chord)}
  aria-expanded={expanded}
  aria-label={iconOnly ? label : undefined}
  title={hint}
  data-testid={testid}
  {onclick}
>
  <Icon name={icon} size={14} />
  {#if !iconOnly}
    <span>{label}</span>
    {#if chord.length > 0}<Kbd {chord} />{/if}
  {/if}
</button>

<style>
  .pill-btn {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
    padding: 0.35rem 0.55rem;
    border: 1px solid transparent;
    border-radius: 999px;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: var(--text-xs);
    line-height: 1;
    cursor: pointer;
  }
  .pill-btn:hover:not(:disabled) {
    color: var(--text);
    background: var(--glass-hover);
  }
  .pill-btn.active {
    color: var(--accent);
    background: var(--accent-muted);
    border-color: var(--accent);
  }
  .pill-btn:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .pill-btn.icon-only {
    padding: 0.35rem 0.45rem;
  }
</style>

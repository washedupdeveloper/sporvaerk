<script lang="ts">
  /** The mark on a side photo's top left: a shape and a colour for where it stands, and a hover
   *  tip saying it. `state` is `shotState`'s answer. */
  import Icon from './Icon.svelte';

  let { state, error }: { state: string; error?: string } = $props();

  const [kind, tip] = $derived(
    state === '!'
      ? ['attention', 'Not viewed yet: open it to check its points']
      : state === 'Needs length'
        ? ['attention', 'Needs its caliper length']
        : state === 'Ready' || state === 'Scaled'
          ? ['ready', state === 'Ready' ? 'Ready to generate' : 'Scaled, ready to generate']
          : state === 'Done'
            ? ['done', 'Outline generated']
            : state === 'Failed'
              ? ['error', `Failed${error ? `: ${error}` : ''}`]
              : ['busy', state],
  );
  const ICONS: Record<string, string> = { attention: 'alert', ready: 'play', busy: 'spinner', done: 'check', error: 'cross' };
</script>

<span class="status {kind}" role="img" aria-label={tip} title={tip}>
  <Icon name={ICONS[kind]} size={13} />
</span>

<style>
  .status {
    position: absolute;
    top: 0.3rem;
    left: 0.3rem;
    z-index: 1;
    display: grid;
    place-items: center;
    width: 1.3rem;
    height: 1.3rem;
    border-radius: 50%;
    color: #fff;
  }
  .attention {
    background: var(--accent);
    color: #111;
  }
  .ready {
    background: #2563eb;
  }
  .busy {
    background: var(--elevated);
    border: 1px solid var(--line-2);
    color: var(--text);
  }
  .done {
    background: #1f7a44;
  }
  .error {
    background: #c02b2b;
  }
  @media (prefers-reduced-motion: no-preference) {
    .busy :global(svg) {
      animation: spin 1s linear infinite;
    }
  }
  @keyframes spin {
    to {
      transform: rotate(1turn);
    }
  }
</style>

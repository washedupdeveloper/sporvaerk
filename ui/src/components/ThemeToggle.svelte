<script lang="ts">
  // Dark unless the user picked light; app.css holds both palettes.
  let light = $state(localStorage.getItem('sporvaerk-theme') === 'light');
  $effect.pre(() => {
    const theme = light ? 'light' : 'dark';
    document.documentElement.dataset.theme = theme;
    localStorage.setItem('sporvaerk-theme', theme);
  });
</script>

<button
  type="button"
  onclick={() => (light = !light)}
  aria-label="Switch to the {light ? 'dark' : 'light'} theme"
  title="Switch theme"
  data-testid="theme-toggle">{light ? '☾' : '☀'}</button
>

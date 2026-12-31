<script lang="ts">
  // The server reads these when it starts and has no route to change them, so this builds the
  // command to run. Defaults match crates/api/src/main.rs.
  let port = $state(8787);
  let db = $state('sporvaerk.db');
  let models = $state('');
  let uiDir = $state('');
  let ort = $state('');
  let model = $state('');

  const quote = (v: string) => (/^[\w./-]+$/.test(v) ? v : `'${v.replaceAll("'", "'\\''")}'`);
  const command = $derived(
    [
      models && `SPORVAERK_MODELS=${quote(models)}`,
      ort && `ORT_DYLIB_PATH=${quote(ort)}`,
      model && `SPORVAERK_MODEL=${model}`,
      `sporvaerk --port ${port || 8787} --db ${quote(db || 'sporvaerk.db')}`,
      uiDir && `--ui-dir ${quote(uiDir)}`,
    ]
      .filter(Boolean)
      .join(' '),
  );
</script>

<details data-testid="server-settings">
  <summary>Server settings</summary>
  <p>These are read when the server starts. Set them here to get the command to run.</p>
  <div class="fields">
    <label>Port <input type="number" min="1" max="65535" bind:value={port} data-testid="server-port" /></label>
    <label>Database file <input bind:value={db} data-testid="server-db" /></label>
    <label>Models folder <input bind:value={models} placeholder="packaged folder" data-testid="server-models" /></label>
  </div>
  <details>
    <summary class="advanced">Advanced</summary>
    <div class="fields">
      <label>Screen files folder <input bind:value={uiDir} placeholder="unset: API only" data-testid="server-ui-dir" /></label>
      <label>Model runtime library <input bind:value={ort} placeholder="path built in" data-testid="server-ort" /></label>
      <label>
        Default model for API calls
        <select bind:value={model} data-testid="server-model">
          <option value="">BiRefNet V2</option>
          <option value="birefnet-v2-lite">BiRefNet V2 lite</option>
        </select>
      </label>
    </div>
  </details>
  <pre data-testid="server-command">{command}</pre>
</details>

<style>
  details {
    color: var(--muted);
    font-size: 0.82rem;
  }
  summary {
    cursor: pointer;
  }
  .fields {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6rem;
    margin: 0.4rem 0;
  }
  input,
  select {
    display: block;
  }
  pre {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    padding: 0.6rem;
    border-radius: var(--radius-sm);
    background: var(--inset);
    color: var(--text);
  }
</style>

// The shell: header, routes, settings, the "what is real" note and global keys.

const go = (hash) => { if (location.hash === hash) render(); else location.hash = hash; };
/** The screens visited here, so Back never leaves the page when it is embedded. */
const trail = [location.hash];
const goBack = () => (trail.length > 1 ? window.history.back() : go('#/library'));
const prefs = { theme: 'dark', tags: false, seen: false, ...(() => { try { return JSON.parse(localStorage.getItem('sporvaerk-prototype-prefs')); } catch { return null; } })() };
function savePrefs(change) {
  Object.assign(prefs, change);
  try { localStorage.setItem('sporvaerk-prototype-prefs', JSON.stringify(prefs)); } catch { /* memory only */ }
  render();
}

function about() {
  savePrefs({ seen: true });
  dialog('About this prototype', [
    el('p', {}, 'A redesign of sporvaerk built from the workflow list. Nothing here talks to the server.'),
    el('h3', {}, 'Works for real'),
    el('p', {}, 'Scale maths, smoothing, symmetry, point and finger-hole editing, placing and turning tools, grid fit, packing, fit checks, undo, and SVG and DXF downloads. Your changes stay in this browser.'),
    el('h3', {}, 'Faked'),
    el('p', {}, 'Paper detection and tracing (the outline always comes from a sample), STL files, the 3D view (drawn here, not the server’s mesh), and auto-arrange.'),
    el('h3', {}, 'Build notes'),
    el('p', {}, 'Turn on “Notes” at the top to mark controls the server supports but today’s screen lacks, and those that need new server work.'),
  ], [{ label: 'Start', class: 'primary' }]);
}

function settingsView() {
  const s = () => state.server;
  const set = (key) => ({ k: `server-${key}`, get: () => s()[key], set: (v) => { s()[key] = v; }, tag: 'server' });
  const flags = `sporvaerk --port ${s().port} --db ${s().db}${s().uiDir ? ` --ui-dir ${s().uiDir}` : ''}`;
  const env = [s().models && `SPORVAERK_MODELS=${s().models}`, s().model !== DEFAULTS.server.model && `SPORVAERK_MODEL=${s().model}`, s().ort && `ORT_DYLIB_PATH=${s().ort}`].filter(Boolean);
  return el('main', { class: 'page narrow settings' },
    el('h1', {}, 'Settings'),
    section('appearance', 'Appearance', segmented({ label: 'Theme', k: 'theme', get: () => prefs.theme, pick: (v) => savePrefs({ theme: v }), options: [['dark', 'Dark'], ['light', 'Light']] }), { open: true }),
    section('server', 'Server', [
      el('p', { class: 'muted small' }, 'These are read when the server starts, so the app shows the command to run.'),
      number({ label: 'Port', w: 'W131', ...set('port'), min: 1, hardMax: 65535, step: 1, unit: '' }),
      text({ label: 'Database file', w: 'W132', ...set('db') }),
      text({ label: 'Models folder', w: 'W134', placeholder: 'packaged folder', ...set('models') }),
      select({ label: 'Default trace model', w: 'W135', ...set('model'), options: [['birefnet-v2', 'BiRefNet V2'], ['birefnet-v2-lite', 'BiRefNet V2 lite']] }),
      advanced('server-adv', [
        text({ label: 'Screen files folder', w: 'W133', placeholder: 'unset: API only', ...set('uiDir') }),
        text({ label: 'Model runtime library', w: 'W136', placeholder: 'path built in', ...set('ort') }),
      ], 'screen files, runtime'),
      el('pre', {}, [...env, flags].join(' \\\n  ')),
    ], { open: true }),
    section('developer', 'Developer', [
      el('p', { class: 'muted small', 'data-w': 'W082' }, 'Scripts can send their own pockets to POST /api/bins/generate, which also takes magnet size and wall thickness. Each layout’s Export shows its request.'),
      button('Reset the demo data', () => confirmThen('Reset the demo?', 'Your changes in this browser are dropped.', 'Reset', () => {
        state = demoState(); Object.assign(history, { undo: [], redo: [] }); draft = null; lui.sel = null; persist(); go('#/library');
      }), { class: 'ghost danger' }),
    ]));
}

const NAV = [['library', 'Library'], ['new', 'New tool'], ['settings', 'Settings']];

function render() {
  const [, page = 'library', arg] = location.hash.split('/');
  const focus = document.activeElement?.dataset?.k;
  const scrolls = [...document.querySelectorAll('[data-scroll]')].map((n) => [n.dataset.scroll, n.scrollTop, n.scrollLeft]);
  const winY = window.scrollY;
  document.documentElement.dataset.theme = prefs.theme;
  document.documentElement.classList.toggle('notes', prefs.tags);
  const view = page === 'tool' ? toolView(+arg) : page === 'layout' ? layoutView(+arg) : page === 'new' ? captureView()
    : page === 'settings' ? settingsView() : libraryView();
  const nav = (cls) => el('nav', { class: cls, 'aria-label': 'Screens', 'data-w': 'W003' }, NAV.map(([id, label]) =>
    el('a', { href: `#/${id}`, 'aria-current': page === id ? 'page' : undefined, 'data-w': id === 'new' && draft ? 'W004' : undefined },
      id === 'new' && draft ? 'Resume photo' : label)));
  document.getElementById('app').replaceChildren(
    el('header', { class: 'top' },
      page !== 'library' && button('← Back', goBack, { class: 'ghost', w: 'W002', k: 'back' }),
      el('a', { class: 'brand', href: '#/library', 'data-w': 'W001' }, el('span', { class: 'mark' }, '◈'), 'sporvaerk'),
      nav('main-nav'),
      el('span', { class: 'grow' }),
      button('Notes', () => savePrefs({ tags: !prefs.tags }), { pressed: prefs.tags, class: 'ghost', title: 'Show build notes', k: 'notes' }),
      button(prefs.theme === 'dark' ? '☀' : '☾', () => savePrefs({ theme: prefs.theme === 'dark' ? 'light' : 'dark' }), { class: 'icon ghost', aria: 'Switch theme', k: 'theme' }),
      button('About', about, { class: 'ghost', k: 'about' })),
    view, nav('bottom-nav'));
  for (const [name, top, left] of scrolls) {
    const n = document.querySelector(`[data-scroll="${name}"]`);
    if (n) Object.assign(n, { scrollTop: top, scrollLeft: left });
  }
  window.scrollTo(0, winY);
  if (focus) document.querySelector(`[data-k="${focus}"]`)?.focus({ preventScroll: true });
}

window.addEventListener('hashchange', () => {
  if (trail.at(-2) === location.hash) trail.pop();
  else trail.push(location.hash);
  Object.assign(ui, { point: null, points: false, hole: 0, turn: 0, edit: 'edit' });
  lui.sel = null;
  document.querySelectorAll('dialog').forEach((n) => n.remove());
  render();
  window.scrollTo(0, 0);
});
window.addEventListener('keydown', (e) => {
  if (!(e.ctrlKey || e.metaKey) || e.defaultPrevented || e.target.closest('input, textarea, select') || location.hash.startsWith('#/new')) return;
  const k = e.key.toLowerCase();
  if (k !== 'z' && k !== 'y') return;
  e.preventDefault();
  (k === 'y' || e.shiftKey ? redo : undo)();
});

render();
if (!prefs.seen) about();

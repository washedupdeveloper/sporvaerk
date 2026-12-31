// Library, the outline editor, the per-tool panels and the tool page.

const ui = { tab: 'tools', query: '', sort: 'new', picked: new Set(), edit: 'edit', point: null, hole: 0, points: false, turn: 0 };

/* ---- library ---- */

function pickPhoto(file) {
  if (!file) return;
  if (!/^image\/(jpeg|png)$/.test(file.type)) {
    toast(`${file.name} is not a JPG or PNG. Export it as JPG and try again.`);
    return;
  }
  const reader = new FileReader();
  reader.onload = () => startCapture(reader.result, false);
  reader.readAsDataURL(file);
}

function dropZone() {
  const input = el('input', { type: 'file', accept: 'image/jpeg,image/png', hidden: true, onchange: (e) => pickPhoto(e.target.files[0]) });
  return el('section', { class: 'drop', 'data-w': 'W006',
    ondragover: (e) => { e.preventDefault(); e.currentTarget.classList.add('over'); },
    ondragleave: (e) => e.currentTarget.classList.remove('over'),
    ondrop: (e) => { e.preventDefault(); e.currentTarget.classList.remove('over'); pickPhoto(e.dataTransfer.files[0]); } },
    el('h2', {}, 'Add a tool from a photo'),
    el('p', { class: 'muted', 'data-w': 'W007' }, 'Lay it on A4, Letter, A3 or Tabloid paper with all four corners in frame, shoot straight down, JPG or PNG.'),
    el('div', { class: 'row' }, input, button('Upload photo', () => input.click(), { class: 'primary', w: 'W005' }),
      button('Try the sample photo', () => startCapture(samplePhoto(), true))));
}

function trashTool(id) {
  commit(() => { toolById(id).trashed = true; ui.picked.delete(id); });
  toast(`${toolById(id).name} moved to the trash.`, { label: 'Undo', run: undo });
}

function makeLayout(type, ids) {
  const id = state.seq + 1;
  commit(() => {
    state.seq = id;
    const layout = newLayout(id, type, `${KIND[type]} ${state.layouts.filter((l) => l.type === type).length + 1}`, []);
    state.layouts.push(layout);
    ids.forEach((t) => addToLayout(layout, t));
  });
  ui.picked.clear();
  go(`#/layout/${id}`);
}

function toolCard(t) {
  const b = bbox(t.pts), picked = ui.picked.has(t.id);
  return el('li', { class: `card ${picked ? 'picked' : ''}`, 'data-w': 'W008' },
    el('button', { type: 'button', class: 'card-open', 'aria-label': `Open ${t.name}`, onclick: () => go(`#/tool/${t.id}`) }, thumb(t.pts, t.holes)),
    el('input', { class: 'name', value: t.name, 'aria-label': 'Tool name', 'data-k': `name-${t.id}`, 'data-w': 'W012',
      onkeydown: (e) => { if (e.key === 'Enter') e.target.blur(); if (e.key === 'Escape') { e.target.value = t.name; e.target.blur(); } },
      onchange: (e) => { const v = e.target.value.trim(); if (v) commit(() => { toolById(t.id).name = v; }); else e.target.value = t.name; } }),
    el('p', { class: 'muted small' }, `${fmt(b.w)} × ${fmt(b.h)} mm · ${t.pts.length} pts`),
    el('p', { class: 'chips' }, el('span', { class: 'chip' }, t.thickness === null ? 'no thickness' : `${fmt(t.thickness)} mm thick`),
      t.holes.length > 0 && el('span', { class: 'chip' }, `${t.holes.length} finger hole${t.holes.length > 1 ? 's' : ''}`)),
    el('div', { class: 'card-actions' },
      el('label', { class: 'pick' }, el('input', { type: 'checkbox', checked: picked, 'data-k': `pick-${t.id}`,
        onchange: (e) => { e.target.checked ? ui.picked.add(t.id) : ui.picked.delete(t.id); render(); } }), 'Select'),
      button('Make bin', () => makeLayout('bin', [t.id]), { w: 'W009', class: 'ghost' }),
      button('🗑', () => trashTool(t.id), { class: 'icon ghost', w: 'W013', title: 'Move to trash', aria: `Move ${t.name} to trash` })));
}

function toolsTab() {
  const q = ui.query.toLowerCase();
  const list = liveTools().filter((t) => t.name.toLowerCase().includes(q));
  list.sort(ui.sort === 'name' ? (a, b) => a.name.localeCompare(b.name) : ui.sort === 'old' ? (a, b) => a.id - b.id : (a, b) => b.id - a.id);
  const grid = el('ul', { class: 'cards' }, list.map(toolCard));
  const picked = [...ui.picked];
  return [
    dropZone(),
    el('div', { class: 'row toolbar' },
      el('input', { type: 'search', placeholder: 'Filter by name', value: ui.query, 'aria-label': 'Filter tools by name', 'data-k': 'filter', 'data-w': 'W010',
        oninput: (e) => { ui.query = e.target.value; render(); } }),
      el('select', { 'aria-label': 'Sort tools', 'data-k': 'sort', 'data-w': 'W011', onchange: (e) => { ui.sort = e.target.value; render(); } },
        [['new', 'Newest first'], ['old', 'Oldest first'], ['name', 'A to Z']].map(([v, l]) => el('option', { value: v, selected: ui.sort === v }, l))),
      el('span', { class: 'grow' }),
      button('New foam sheet', () => makeLayout('foam', picked), { w: 'W018' }),
      button('New tray', () => makeLayout('tray', picked), { w: 'W019' })),
    picked.length > 0 && el('div', { class: 'selection-bar' }, el('strong', {}, `${picked.length} selected`),
      Object.entries(KIND).map(([type, label]) => button(`Make ${label.toLowerCase()}`, () => makeLayout(type, picked), { class: 'primary' })),
      button('Clear', () => { ui.picked.clear(); render(); }, { class: 'ghost' })),
    list.length ? grid : el('p', { class: 'empty' }, liveTools().length ? `Nothing matches “${ui.query}”.` : 'No tools yet. Add a photo above.'),
  ];
}

function layoutsTab() {
  return [
    el('div', { class: 'row toolbar' }, Object.entries(KIND).map(([type, label]) =>
      button(`New ${label.toLowerCase()}`, () => makeLayout(type, []), { class: 'primary', w: type === 'foam' ? 'W018' : type === 'tray' ? 'W019' : 'W050' }))),
    el('ul', { class: 'cards' }, state.layouts.map((l) => el('li', { class: 'card' },
      el('button', { type: 'button', class: 'card-open', onclick: () => go(`#/layout/${l.id}`) },
        el('span', { class: 'kind' }, KIND[l.type]), el('strong', {}, l.name),
        el('span', { class: 'muted small' }, l.type === 'bin' ? `${l.items.length} tool(s) · ${l.opts.gx}×${l.opts.gy}` : `${l.items.length || 'all'} tools`)),
      el('div', { class: 'card-actions' }, button('Delete', () => {
        commit(() => { state.layouts = state.layouts.filter((x) => x.id !== l.id); });
        toast(`${l.name} deleted.`, { label: 'Undo', run: undo });
      }, { class: 'ghost' }))))),
    !state.layouts.length && el('p', { class: 'empty' }, 'No layouts yet.'),
  ];
}

function trashTab() {
  const gone = state.tools.filter((t) => t.trashed);
  const purge = (ids) => commit(() => {
    state.tools = state.tools.filter((t) => !ids.includes(t.id));
    state.layouts.forEach((l) => { l.items = l.items.filter((i) => !ids.includes(i.tool)); });
    setTimeout(() => { history.undo = []; history.redo = []; render(); }); // forever means no undo
  });
  return [
    gone.length > 0 && el('div', { class: 'row toolbar' }, el('span', { class: 'grow' }),
      button('Empty trash', () => confirmThen('Empty the trash?', `${gone.length} tool(s) will be deleted forever.`, 'Delete forever', () => purge(gone.map((t) => t.id))),
        { class: 'danger', w: 'W017' })),
    el('ul', { class: 'cards' }, gone.map((t) => el('li', { class: 'card' }, thumb(t.pts), el('strong', {}, t.name),
      el('div', { class: 'card-actions' },
        button('Restore', () => commit(() => { toolById(t.id).trashed = false; }), { w: 'W015' }),
        button('Delete forever', () => confirmThen(`Delete ${t.name} forever?`, 'It leaves every layout too.', 'Delete forever', () => purge([t.id])),
          { class: 'danger ghost', w: 'W016' }))))),
    !gone.length && el('p', { class: 'empty' }, 'The trash is empty.'),
  ];
}

function libraryView() {
  const gone = state.tools.filter((t) => t.trashed).length;
  const tabs = [['tools', `Tools (${liveTools().length})`], ['layouts', `Layouts (${state.layouts.length})`], ['trash', `Trash (${gone})`]];
  return el('main', { class: 'page' },
    el('div', { class: 'tabs', role: 'tablist' }, tabs.map(([id, label]) =>
      el('button', { type: 'button', role: 'tab', 'aria-selected': String(ui.tab === id), 'data-k': `tab-${id}`, 'data-w': id === 'trash' ? 'W014' : undefined,
        onclick: () => { ui.tab = id; render(); } }, label))),
    ui.tab === 'tools' ? toolsTab() : ui.tab === 'layouts' ? layoutsTab() : trashTab());
}

/* ---- outline editor (capture and tool page) ---- */

/** `doc` reads and writes one ring: get, preview (while dragging), save, undo, redo, reset. */
function editorKeys(e, doc) {
  const pts = doc.get(), k = e.key.toLowerCase(), mod = e.ctrlKey || e.metaKey;
  const arrows = { arrowleft: [-1, 0], arrowright: [1, 0], arrowup: [0, -1], arrowdown: [0, 1] };
  if (mod && (k === 'z' || k === 'y')) (k === 'y' || e.shiftKey ? doc.redo : doc.undo)();
  else if (mod) return;
  else if (arrows[k] && ui.point !== null) {
    const by = e.shiftKey ? 2 : 0.5;
    doc.save(pts.map((p, i) => (i === ui.point ? [p[0] + arrows[k][0] * by, p[1] + arrows[k][1] * by] : p)));
  } else if ((k === 'delete' || k === 'backspace') && ui.point !== null) removePoint(doc, ui.point);
  else if (k === 'v' || k === 'a') { ui.edit = 'edit'; render(); }
  else if (k === 'x') { ui.edit = 'remove'; render(); }
  else if (k === 'escape') { ui.edit = 'edit'; ui.point = null; render(); }
  else if (k === '?') editorHelp();
  else if (k === '[' || k === ']') { ui.point = ((ui.point ?? 0) + (k === ']' ? 1 : pts.length - 1)) % pts.length; render(); }
  else return;
  e.preventDefault();
  e.stopPropagation();
}

function removePoint(doc, i) {
  if (doc.get().length <= 3) { toast('An outline keeps at least three points.'); return; }
  ui.point = null;
  doc.save(doc.get().filter((_, k) => k !== i));
}

const editorHelp = () => dialog('Point editor keys', el('dl', { class: 'keys' },
  [['V or A', 'Move and add points'], ['X', 'Remove points'], ['Del, Backspace', 'Delete the selected point'], ['Arrows', 'Nudge 0.5 mm (Shift 2 mm)'],
    ['[ and ]', 'Select the previous or next point'], ['Ctrl+Z, Ctrl+Shift+Z', 'Undo, redo'], ['Esc', 'Back to Move']].flatMap(([a, b]) => [el('dt', {}, a), el('dd', {}, b)])));

/** Canvas drawing and press handling for a ring's points. */
const ringMarkup = (pts, px) => `<path class="outline" d="${d(pts)}" data-hit="ring:0"/>${pts.map((p, i) =>
  handle(p[0], p[1], `pt:${i}`, px, '', `point ${ui.point === i ? 'selected' : ''} ${ui.edit === 'remove' ? 'removing' : ''}`, 3.5)).join('')}`;

function ringDown(doc, hit, at) {
  const pts = doc.get();
  if (!hit || (hit[0] !== 'pt' && hit[0] !== 'ring')) return null;
  let i = +hit[1], next = pts;
  if (hit[0] === 'ring') {
    if (ui.edit !== 'edit') return null;
    // press on an edge: add a point there and drag it
    let best = 0;
    pts.forEach((p, k) => { if (segmentDistance(at, p, pts[(k + 1) % pts.length]) < segmentDistance(at, pts[best], pts[(best + 1) % pts.length])) best = k; });
    i = best + 1;
    next = [...pts.slice(0, i), at, ...pts.slice(i)];
  } else if (ui.edit === 'remove') { removePoint(doc, i); return null; }
  ui.point = i;
  const grab = [at[0] - next[i][0], at[1] - next[i][1]];
  let moved = next;
  return {
    move: (p) => { moved = next.map((q, k) => (k === i ? [p[0] - grab[0], p[1] - grab[1]] : q)); doc.preview(moved); },
    up: () => { if (moved !== pts) doc.save(moved); else render(); },
  };
}

function editorBar(doc) {
  return el('div', { class: 'row editor-bar' },
    el('span', { class: 'segmented', 'data-w': 'W041' },
      button('Move / add', () => { ui.edit = 'edit'; render(); }, { pressed: ui.edit === 'edit', w: 'W043', title: 'Drag a point, or press the outline to add one (V)', k: 'ed-edit' }),
      button('Remove', () => { ui.edit = 'remove'; render(); }, { pressed: ui.edit === 'remove', w: 'W044', title: 'Click a point to remove it (X)', k: 'ed-remove' })),
    button('↶', doc.undo, { disabled: !doc.canUndo(), w: 'W045', title: 'Undo (Ctrl+Z)', aria: 'Undo point edit' }),
    button('↷', doc.redo, { disabled: !doc.canRedo(), title: 'Redo (Ctrl+Shift+Z)', aria: 'Redo point edit' }),
    doc.reset && button('Back to traced', doc.reset, { disabled: !doc.edited(), w: 'W046' }),
    button('Keys ?', editorHelp, { w: 'W047', class: 'ghost' }),
    el('span', { class: 'muted small', 'data-w': 'W048 W042' }, `${doc.get().length} points · ${ui.point === null ? 'drag a point, arrows nudge it' : `point ${ui.point + 1} selected`} · saved as you go`));
}

/* ---- finger holes, turn, thickness: shared by the tool page, capture and the bin editor ---- */

/** Fields for the selected finger hole of a tool. */
function holePanel(toolId) {
  const t = () => toolById(toolId), holes = t().holes;
  ui.hole = clamp(ui.hole, 0, Math.max(0, holes.length - 1));
  const c = () => t().holes[ui.hole], key = `hole-${toolId}-${ui.hole}`;
  const field = (label, prop, o = {}) => number({ label, k: `${key}-${prop}`, get: () => c()[prop], set: (v) => { c()[prop] = v; }, step: 0.5, ...o });
  return [
    el('div', { class: 'row' },
      button('+ Add notch', () => commit(() => { t().holes.push(notchFor(t().pts)); ui.hole = t().holes.length - 1; }),
        { w: 'W083', class: 'primary', title: '44 × 26 mm on the long edge', k: 'add-notch' }),
      holes.length > 0 && button('Clear all', () => commit(() => { t().holes = []; }), { class: 'ghost danger', w: 'W090' })),
    !holes.length && el('p', { class: 'muted small' }, 'No finger holes yet.'),
    holes.length > 0 && el('div', { class: 'row' }, el('span', { class: 'segmented' }, holes.map((_, i) =>
      button(`Hole ${i + 1}`, () => { ui.hole = i; render(); }, { pressed: i === ui.hole, k: `hole-tab-${i}` }))),
      button('Remove', () => commit(() => { t().holes.splice(ui.hole, 1); }), { class: 'ghost danger', w: 'W090' })),
    holes.length > 0 && [
      select({ label: 'Shape', k: `${key}-shape`, w: 'W084', get: () => c().shape, set: (v) => reshape(c(), v), options: SHAPES.map((s) => [s, s.replaceAll('_', ' ')]) }),
      byRadius(c().shape)
        ? field('Radius', 'r', { w: 'W085', min: 1, max: 60 })
        : el('div', { 'data-w': 'W086' }, field('Width', 'w', { min: 2, max: 120 }), field('Height', 'h', { min: 2, max: 120 })),
      advanced(`hole-adv`, [
        field('Depth', 'depth', { w: 'W087', min: 0.5, blank: 'pocket depth', from: 10, def: null, help: 'Blank follows the pocket. Never shallower than 5 mm.' }),
        el('div', { 'data-w': 'W088' }, field('Position X', 'x', { tag: 'new' }), field('Position Y', 'y', { tag: 'new' }),
          field('Angle', 'rot', { min: -180, max: 180, step: 1, unit: '°', def: 0, tag: 'new' })),
        c().shape === 'rounded_square' && field('Corner radius', 'corner', { w: 'W089', min: 0, blank: '20 % of short side', def: null, tag: 'new' }),
        c().shape !== 'rounded_square' && el('p', { class: 'muted small', 'data-w': 'W089' }, 'Corner radius applies to the rounded square shape.'),
      ], 'depth, position, angle, corner'),
    ],
  ];
}

/** Turn and straighten the saved outline; finger holes turn with it. */
function turnTool(id, deg) {
  commit(() => {
    const t = toolById(id), turned = t.pts.map((p) => turnPoint(p, deg)), b = bbox(turned);
    t.pts = turned.map(([x, y]) => [x - b.cx, y - b.cy]);
    t.holes.forEach((c) => {
      const [x, y] = turnPoint([c.x, c.y], deg);
      Object.assign(c, { x: x - b.cx, y: y - b.cy, rot: c.rot + deg });
    });
  });
  ui.turn = 0;
  render();
}

/** Thickness and the depth profile of a tool (or of the draft being captured). */
function depthFields(get, newTool) {
  const t = get;
  const set = (i, j, v) => { t().stations[i][j] = v; };
  return [
    number({ label: 'Tool thickness', k: 'thickness', w: 'W100', get: () => t().thickness, set: (v) => { t().thickness = v; }, min: 0.5, step: 0.5, blank: 'use bin depth',
      from: 10, def: null, tag: newTool ? 'new' : 'server', help: 'Sets this tool’s pocket depth in every bin. Blank uses the bin’s cutout depth.' }),
    advanced('depth-adv', [
      el('div', { class: 'field', 'data-w': 'W101' },
        el('div', { class: 'field-head' }, el('label', {}, 'Thickness profile'), help('Thickness at positions along the tool, for stepped pocket depths.'), tag('new')),
        el('table', { class: 'stations' },
          el('tbody', {}, t().stations.map((s, i) => el('tr', {},
            ['u', 't'].map((j) => el('td', {}, el('input', { class: 'num', value: s[j], inputmode: 'decimal', 'aria-label': j === 'u' ? 'Position along the tool, mm' : 'Thickness, mm', 'data-k': `st-${i}-${j}`,
              onchange: (e) => { const v = Number(e.target.value); if (Number.isFinite(v) && v >= 0) commit(() => set(i, j, v)); else render(); } }), j === 'u' ? ' mm along' : ' mm thick')),
            el('td', {}, button('✕', () => commit(() => { t().stations.splice(i, 1); }), { class: 'icon ghost', aria: 'Remove station' })))))),
        button('+ Add station', () => commit(() => { const last = t().stations.at(-1); t().stations.push({ u: last ? last.u + 20 : 0, t: last?.t ?? 10 }); }), { k: 'add-station' })),
      number({ label: 'Depth step', k: 'dstep', w: 'W102', get: () => t().step, set: (v) => { t().step = v; }, min: 0, step: 0.1, def: 0.1, tag: 'new', help: '0.1 mm for a printer, 1 to 2 mm for foam cut by hand.' }),
      number({ label: 'Profile direction', k: 'axis', w: 'W103', get: () => t().axis, set: (v) => { t().axis = v; }, min: -180, hardMax: 180, step: 5, unit: '°', def: 0, tag: 'new' }),
      el('div', { 'data-w': 'W104' },
        toggle({ label: 'Smooth this outline again when cutting', k: 'resmooth', get: () => t().smoothed, set: (v) => { t().smoothed = v; }, tag: newTool ? 'new' : 'server' }),
        number({ label: 'Cutting smoothing', k: 'cutsmooth', get: () => t().smoothLevel, set: (v) => { t().smoothLevel = v; }, min: 0, max: 1, step: 0.05, unit: '', def: 0.5, tag: newTool ? 'new' : 'server' })),
    ], 'profile, step, direction, cutting smoothness'),
  ];
}

/* ---- tool page ---- */

/** The point editor over a saved tool: edits go straight to the library, with the app's undo. */
function toolDoc(id, redraw) {
  return {
    get: () => toolById(id).pts,
    preview: (pts) => { live(() => { toolById(id).pts = pts; }); redraw(); },
    save: (pts) => commit(() => { toolById(id).pts = pts; }),
    undo, redo, canUndo: () => history.undo.length > 0, canRedo: () => history.redo.length > 0,
  };
}

function toolView(id) {
  const t = toolById(id);
  if (!t || t.trashed) return el('main', { class: 'page' }, el('p', {}, 'That tool is gone.'), button('Back to the library', () => go('#/library')));
  let board;
  const doc = toolDoc(id, () => board.draw());
  board = canvas({
    key: `tool-${id}`, label: `Outline of ${t.name}`, zoomW: 'W020',
    bounds: () => { const b = bbox(toolById(id).pts); return [b.x0 - 30, b.y0 - 25, b.w + 60, b.h + 50]; },
    draw: (px) => {
      const tool = toolById(id);
      if (ui.points) return ringMarkup(tool.pts, px);
      const ghost = ui.turn ? `<path class="ghost-outline" d="${d(tool.pts.map((p) => turnPoint(p, ui.turn)))}"/>` : '';
      return `<path class="pocket" d="${d(tool.pts)}"/>${ghost}${tool.holes.map((c, i) => {
        const [w] = cutSize(c), [hx, hy] = turnPoint([w / 2 + 14 * px, 0], c.rot);
        return `<path class="hole ${i === ui.hole ? 'selected' : ''}" d="${d(cutRing(c))}" data-hit="hole:${i}"/>${i === ui.hole ? handle(c.x + hx, c.y + hy, `spin:${i}`, px, '↻') : ''}`;
      }).join('')}`;
    },
    down: (hit, at, e) => {
      if (ui.points) return ringDown(doc, hit, at);
      if (!hit) return null;
      const i = +hit[1], c = () => toolById(id).holes[i];
      ui.hole = i;
      const grab = [at[0] - c().x, at[1] - c().y];
      return {
        move: (p, ev) => live(() => {
          if (hit[0] === 'hole') Object.assign(c(), { x: +fmt(p[0] - grab[0], 2), y: +fmt(p[1] - grab[1], 2) });
          else c().rot = dragAngle(c(), p, ev);
        }),
        up: () => { done(); render(); },
      };
    },
    keydown: (e) => { if (ui.points) editorKeys(e, doc); },
  });
  const used = state.layouts.filter((l) => l.items.some((i) => i.tool === id));
  return el('main', { class: 'editor two' },
    el('section', { class: 'stage', 'data-w': 'W088' },
      el('div', { class: 'row editor-head' },
        el('input', { class: 'title', value: t.name, 'aria-label': 'Tool name', 'data-k': 'tool-name',
          onchange: (e) => { const v = e.target.value.trim(); if (v) commit(() => { toolById(id).name = v; }); } }),
        el('span', { class: 'grow' }),
        button(ui.points ? 'Done editing points' : 'Edit points', () => { ui.points = !ui.points; ui.point = null; render(); }, { tag: 'new' })),
      ui.points && editorBar(doc),
      board.node,
      el('p', { class: 'hint' }, ui.points ? 'Press the outline to add a point.' : 'Drag a finger hole to move it, drag ↻ to turn it (Shift turns freely).')),
    el('aside', { class: 'inspector', 'data-scroll': 'tool' },
      section('tool-holes', 'Finger holes', holePanel(id), { open: true, summary: `${t.holes.length}` }),
      section('tool-turn', 'Outline', [
        number({ label: 'Turn by', k: 'turn', w: 'W098', get: () => ui.turn, set: (v) => { ui.turn = v; }, min: -45, max: 45, step: 0.1, unit: '°', onlive: () => board.draw() }),
        el('div', { class: 'row' }, button('Turn', () => turnTool(id, ui.turn), { class: 'primary', k: 'apply-turn' }),
          button('Straighten', () => { const by = straightenAngle(toolById(id).pts); turnTool(id, by); toast(`Turned ${fmt(by)}°.`); }, { w: 'W099' })),
      ], { open: true }),
      section('tool-depth', 'Depth', depthFields(() => toolById(id)), { open: true, summary: t.thickness === null ? 'bin depth' : `${fmt(t.thickness)} mm` }),
      section('tool-use', 'Use this tool', [
        button('Make a bin with it', () => makeLayout('bin', [id]), { class: 'primary', w: 'W009' }),
        used.map((l) => button(`Open ${l.name}`, () => go(`#/layout/${l.id}`), { class: 'ghost' })),
        button('Move to trash', () => { trashTool(id); go('#/library'); }, { class: 'ghost danger' }),
      ], { open: true })));
}

/** Degrees from a cut's centre to the pointer, snapped near a quarter turn (Shift: no snap). */
function dragAngle(centre, point, e) {
  let deg = (Math.atan2(point[1] - centre.y, point[0] - centre.x) * 180) / Math.PI;
  const quarter = Math.round(deg / 90) * 90;
  if (!e.shiftKey && Math.abs(deg - quarter) <= 2) deg = quarter;
  return +deg.toFixed(1);
}

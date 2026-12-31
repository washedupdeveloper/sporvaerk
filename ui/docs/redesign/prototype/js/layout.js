// One editor for every output: a Gridfinity bin (placed by hand), a tray or drawer foam (packed).

const lui = { sel: null, view: null, side: true, snap: 0, lastSnap: 1, prev: {} };

/** Where a tool or channel was before its last move, for "Put back". */
const remember = (key, value) => { lui.prev[key] = copy(value); };

function dragItem(layout, i) {
  const id = layout.id, item = () => layoutById(id).items[i];
  return (hit, at) => {
    const start = copy(item()), grab = [at[0] - start.x, at[1] - start.y];
    let moved = false;
    return {
      move: (p, e) => live(() => {
        const l = layoutById(id), it = item();
        if (hit[0] === 'turn') it.rot = dragAngle({ x: it.x, y: it.y }, p, e) % 360;
        else {
          const to = (v) => (lui.snap ? Math.round(v / lui.snap) * lui.snap : +v.toFixed(2));
          Object.assign(it, { x: to(p[0] - grab[0]), y: to(p[1] - grab[1]) });
        }
        keepInside(l, it);
        moved = true;
      }),
      up: () => {
        const l = layoutById(id);
        if (moved) remember(`tool-${id}-${start.tool}`, start);
        if (hit[0] === 'turn' && moved && l.opts.gridAuto) live(() => fitGrid(l));
        done();
        render();
      },
    };
  };
}

function nudgeSelected(layout, e) {
  const by = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
  const s = lui.sel;
  if ((e.key === 'Delete' || e.key === 'Backspace') && s) removeFromLayout(layout.id, s);
  else if (by && s) {
    const step = e.shiftKey ? 2 : 0.5;
    commit(() => {
      const l = layoutById(layout.id), t = s.kind === 'tool' ? l.items[s.i] : l.channels[s.i];
      t.x = +(t.x + by[0] * step).toFixed(2);
      t.y = +(t.y + by[1] * step).toFixed(2);
      if (s.kind === 'tool') keepInside(l, t);
      else keepCut(l, t);
    });
  } else if (e.key.toLowerCase() === 'c' && !e.ctrlKey) addChannel(layout.id);
  else if (e.key.toLowerCase() === 'g') toggleSnap();
  else if (e.key === '?') planeHelp();
  else if (e.key === 'v' || e.key === 'Escape') { lui.sel = null; render(); }
  else return;
  e.preventDefault();
}

const planeHelp = () => dialog('Layout keys', el('dl', { class: 'keys' },
  [['Drag', 'Move a tool or channel; drag empty space to pan'], ['Wheel or pinch', 'Zoom about the pointer'], ['Arrows', 'Nudge 0.5 mm (Shift 2 mm)'],
    ['Del', 'Take the selection off the board'], ['C', 'Add a finger channel'], ['G', 'Snap on or off'], ['V or Esc', 'Deselect'], ['Ctrl+Z, Ctrl+Shift+Z', 'Undo, redo']]
    .flatMap(([a, b]) => [el('dt', {}, a), el('dd', {}, b)])));

function toggleSnap() {
  if (lui.snap) { lui.lastSnap = lui.snap; lui.snap = 0; } else lui.snap = lui.lastSnap;
  render();
}
function addChannel(id) {
  const l = layoutById(id);
  if (l.type !== 'bin') return;
  lui.sel = { kind: 'channel', i: l.channels.length };
  commit(() => {
    const b = layoutById(id);
    b.channels.push({ shape: 'stadium', x: (b.opts.gx * GRID) / 2, y: (b.opts.gy * GRID) / 2, r: 6, w: 40, h: 12, rot: 0, depth: null, corner: null });
  });
}
function removeFromLayout(id, sel) {
  lui.sel = null;
  commit(() => {
    const l = layoutById(id);
    (sel.kind === 'tool' ? l.items : l.channels).splice(sel.i, 1);
    if (sel.kind === 'tool' && l.items.length && l.type === 'bin') fitGrid(l);
  });
  toast('Removed from the layout.', { label: 'Undo', run: undo });
}

/** Pack the board afresh. The server nests but returns no positions yet, so this is simulated. */
function autoArrange(id) {
  const l = layoutById(id), o = l.opts, tools = l.items.filter((i) => isLive(i.tool)).map((i) => toolById(i.tool));
  if (!tools.length) return;
  const sizes = [];
  for (let x = 1; x <= 10; x++) for (let y = 1; y <= 10; y++) sizes.push([x, y]);
  sizes.sort((a, b) => a[0] * a[1] - b[0] * b[1] || Math.max(...a) - Math.max(...b));
  for (const [gx, gy] of o.gridAuto ? sizes : [[o.gx, o.gy]]) {
    const packed = shelfPack(tools, gx * GRID, gy * GRID, o.clearance, Math.max(o.padding, 1.2), insetOf(o));
    if (packed.left) continue;
    commit(() => {
      const b = layoutById(id);
      Object.assign(b.opts, { gx, gy });
      b.items = packed.pockets.map((p) => ({ tool: p.tool.id, x: p.x, y: p.y, rot: p.rot }));
    });
    return;
  }
  toast('Those tools do not fit this grid.');
}

/* ---- 2D plane ---- */

function planeMarkup(layout, p, px) {
  const o = layout.opts, bin = layout.type === 'bin', sel = lui.sel, m = p.inset;
  let out = `<rect class="floor" width="${p.W}" height="${p.H}" rx="3.75"/>`;
  if (layout.type !== 'foam')
    for (let x = GRID; x < p.W - 1; x += GRID) out += `<path class="grid-line" d="M${x} 0V${p.H}"/>`;
  if (layout.type !== 'foam')
    for (let y = GRID; y < p.H - 1; y += GRID) out += `<path class="grid-line" d="M0 ${y}H${p.W}"/>`;
  out += `<rect class="keepout" x="${m}" y="${m}" width="${Math.max(p.W - 2 * m, 0)}" height="${Math.max(p.H - 2 * m, 0)}"/>`;
  const bad = new Set(p.checks.filter((c) => c.level === 'bad').map((c) => c.tool));
  p.pockets.forEach((k) => {
    const i = bin ? layout.items.indexOf(k.item) : -1;
    const on = sel?.kind === 'tool' && (bin ? sel.i === i : sel.i === k.tool.id), box = bbox(k.ring);
    const name = box.w > k.tool.name.length * 6 * px ? k.tool.name.replace(/[<&]/g, '') : '';
    out += `<g class="placed ${on ? 'selected' : ''} ${bad.has(k.tool.id) ? 'bad' : ''}" data-hit="${bin ? 'tool' : 'packed'}:${bin ? i : k.tool.id}">
<path class="pocket" d="${d(k.ring)}"/><path class="outline" d="${d(k.outline)}"/>${k.holes.map((c) => `<path class="hole" d="${d(cutRing(c))}"/>`).join('')}
<text class="label" x="${box.cx}" y="${box.cy}" font-size="${11 * px}">${name}</text></g>`;
  });
  if (!bin) return out + `<path class="ruler" d="M0 ${p.H + 8}h100m-100 -3v6m100 -6v6"/><text class="dim start" x="104" y="${p.H + 11}" font-size="${11 * px}">100 mm</text>`;
  layout.channels.forEach((c, i) => {
    const on = sel?.kind === 'channel' && sel.i === i;
    out += `<path class="channel ${on ? 'selected' : ''}" d="${d(cutRing(c))}" data-hit="channel:${i}"/>`;
    if (on) {
      const [hx, hy] = turnPoint([cutSize(c)[0] / 2 + 16 * px, 0], c.rot);
      out += handle(c.x + hx, c.y + hy, `spin:${i}`, px, '↻');
    }
  });
  const k = sel?.kind === 'tool' && p.pockets.find((q) => q.item === layout.items[sel.i]);
  if (k) {
    const b = bbox(k.ring), label = (x, y, v) => `<text class="dim" x="${x}" y="${y}" font-size="${11 * px}">${fmt(v)}</text>`;
    out += `<path class="measure" d="M${m} ${b.cy}H${b.x0}M${b.x1} ${b.cy}H${p.W - m}M${b.cx} ${m}V${b.y0}M${b.cx} ${b.y1}V${p.H - m}"/>`
      + label((m + b.x0) / 2, b.cy - 3 * px, b.x0 - m) + label((b.x1 + p.W - m) / 2, b.cy - 3 * px, p.W - m - b.x1)
      + label(b.cx + 12 * px, (m + b.y0) / 2, b.y0 - m) + label(b.cx + 12 * px, (b.y1 + p.H - m) / 2, p.H - m - b.y1);
    out += handle(b.x1 + 14 * px, b.y0 - 6 * px, `turn:${sel.i}`, px, '↻');
  }
  return out;
}

function planeCanvas(layout) {
  const id = layout.id;
  return canvas({
    key: `plane-${id}`, label: '2D layout', w: 'W053 W092', zoomW: 'W059',
    bounds: () => { const p = plan(layoutById(id)); return [-12, -12, p.W + 24, p.H + 36]; },
    draw: (px) => planeMarkup(layoutById(id), plan(layoutById(id)), px),
    down: (hit, at) => {
      if (!hit) { if (!lui.sel) return null; lui.sel = null; return { up: render }; } // render after the pan, not during it
      const [kind, n] = [hit[0], +hit[1]], l = layoutById(id);
      if (kind === 'packed') { lui.sel = { kind: 'tool', i: n }; return { up: render }; }
      if (kind === 'tool' || kind === 'turn') {
        lui.sel = { kind: 'tool', i: n };
        return dragItem(l, n)(hit, at);
      }
      lui.sel = { kind: 'channel', i: n };
      const c = () => layoutById(id).channels[n], start = copy(c()), grab = [at[0] - start.x, at[1] - start.y];
      let moved = false;
      return {
        move: (p, e) => live(() => {
          const to = (v) => (lui.snap ? Math.round(v / lui.snap) * lui.snap : +v.toFixed(2));
          if (kind === 'spin') c().rot = dragAngle(c(), p, e);
          else Object.assign(c(), { x: to(p[0] - grab[0]), y: to(p[1] - grab[1]) });
          keepCut(layoutById(id), c());
          moved = true;
        }),
        up: () => { if (moved) remember(`channel-${id}-${n}`, start); done(); render(); },
      };
    },
    keydown: (e) => { if (layoutById(id).type === 'bin') nudgeSelected(layoutById(id), e); },
  });
}

/* ---- panels ---- */

function toolShelf(layout) {
  const bin = layout.type === 'bin', on = new Map(layout.items.map((i, n) => [i.tool, n])), id = layout.id;
  return el('aside', { class: 'shelf', 'data-scroll': 'shelf', 'data-w': bin ? 'W050' : layout.type === 'foam' ? 'W115' : 'W125' },
    el('h2', {}, bin ? 'Tools' : 'Tools to place'),
    !bin && el('p', { class: 'muted small' }, layout.items.length ? `${layout.items.length} chosen` : 'None ticked, so all are placed.'),
    el('ul', {}, liveTools().map((t) => {
      const n = on.get(t.id), there = n !== undefined;
      const pick = () => { lui.sel = there || !bin ? { kind: 'tool', i: bin ? n : t.id } : null; if (bin && !there) add(); else render(); };
      const add = () => { lui.sel = { kind: 'tool', i: layout.items.length }; commit(() => addToLayout(layoutById(id), t.id)); };
      return el('li', { class: there ? 'on' : '' },
        !bin && el('input', { type: 'checkbox', checked: there, 'aria-label': `Place ${t.name}`, 'data-k': `place-${t.id}`,
          onchange: (e) => commit(() => { const l = layoutById(id); l.items = e.target.checked ? l.items.concat({ tool: t.id, x: 0, y: 0, rot: 0 }) : l.items.filter((i) => i.tool !== t.id); }) }),
        el('button', { type: 'button', class: 'shelf-tool', onclick: pick, 'data-k': `shelf-${t.id}` }, thumb(t.pts), el('span', {}, t.name)),
        bin && (there ? button('✕', () => removeFromLayout(id, { kind: 'tool', i: n }), { class: 'icon ghost', w: 'W052', aria: `Remove ${t.name}` })
          : button('+', add, { class: 'icon', w: 'W051', aria: `Add ${t.name}` })));
    })));
}

function selectionPanel(layout) {
  const s = lui.sel, id = layout.id, o = layout.opts;
  if (!s) return null;
  const putBack = (key, apply) => lui.prev[key] && button('Put back', () => commit(() => apply(copy(lui.prev[key]))), { w: 'W056', class: 'ghost' });
  if (s.kind === 'channel') {
    const c = () => layoutById(id).channels[s.i];
    if (!c()) return null;
    const k = `ch-${id}-${s.i}`;
    const f = (label, prop, extra = {}) => number({ label, k: `${k}-${prop}`, get: () => c()[prop], set: (v) => { c()[prop] = v; keepCut(layoutById(id), c()); }, step: 0.5, ...extra });
    return section('sel', `Channel ${s.i + 1}`, [
      select({ label: 'Shape', k: `${k}-shape`, w: 'W093', get: () => c().shape, set: (v) => reshape(c(), v), options: SHAPES.map((x) => [x, x.replaceAll('_', ' ')]) }),
      byRadius(c().shape) ? f('Radius', 'r', { w: 'W094', min: 1, max: 40 })
        : el('div', { 'data-w': 'W094' }, f('Width', 'w', { min: 2, max: 200 }), f('Height', 'h', { min: 2, max: 80 })),
      advanced('channel-adv', [
        f('Depth', 'depth', { w: 'W095', min: 0.5, blank: 'bin depth', from: o.depth, def: null }),
        f('Angle', 'rot', { w: 'W096', min: -180, max: 180, step: 1, unit: '°', def: 0, tag: 'new' }),
        f('Position X', 'x'), f('Position Y', 'y'),
      ], 'depth, angle, position'),
      el('div', { class: 'row' }, putBack(`channel-${id}-${s.i}`, (v) => { layoutById(id).channels[s.i] = v; }),
        button('Remove channel', () => removeFromLayout(id, s), { w: 'W097', class: 'ghost danger' })),
    ], { open: true });
  }
  const tool = toolById(layout.type === 'bin' ? layout.items[s.i]?.tool : s.i);
  if (!tool) return null;
  const depth = layout.type === 'bin' ? pocketDepth(tool, o) : o.toolDepth;
  if (layout.type !== 'bin')
    return section('sel', tool.name, [el('p', { class: 'muted small' }, 'Position and turn are chosen by the packer.'),
      button('Edit this tool', () => go(`#/tool/${tool.id}`), { class: 'ghost' })], { open: true });
  const it = () => layoutById(id).items[s.i], k = `it-${id}-${s.i}`;
  const f = (label, prop, extra = {}) => number({ label, k: `${k}-${prop}`, get: () => +fmt(it()[prop], 2), set: (v) => { it()[prop] = v; keepInside(layoutById(id), it()); }, step: 0.5, ...extra });
  return section('sel', tool.name, [
    el('p', { class: 'readout' }, `Cut ${fmt(depth, 2)} mm deep${tool.thickness === null ? ' (bin depth)' : ' (tool thickness)'}`),
    f('X', 'x', { w: 'W054' }), f('Y', 'y'),
    f('Turn', 'rot', { w: 'W055', min: -180, hardMax: 360, step: 1, unit: '°' }),
    el('div', { class: 'row' }, putBack(`tool-${id}-${tool.id}`, (v) => { layoutById(id).items[s.i] = v; }),
      button('Remove from bin', () => removeFromLayout(id, s), { class: 'ghost danger' }),
      button('Edit tool', () => go(`#/tool/${tool.id}`), { class: 'ghost' })),
    section('sel-holes', 'Finger holes', holePanel(tool.id), { summary: `${tool.holes.length}` }),
    section('sel-depth', 'Tool depth and outline', [
      number({ label: 'Tool thickness', k: `${k}-th`, get: () => toolById(tool.id).thickness, set: (v) => { toolById(tool.id).thickness = v; }, min: 0.5, step: 0.5, blank: 'bin depth', from: o.depth, def: null, tag: 'server' }),
      button('Straighten', () => turnTool(tool.id, straightenAngle(toolById(tool.id).pts))),
    ], { summary: tool.thickness === null ? 'bin depth' : `${fmt(tool.thickness)} mm` }),
  ], { open: true });
}

/** A number bound to the layout's options. */
function option(layout, key, label, w, extra) {
  const id = layout.id;
  return number({ label, w, k: `opt-${key}`, get: () => layoutById(id).opts[key],
    set: (v) => { const l = layoutById(id); l.opts[key] = v; if (l.type === 'bin') settle(l); },
    def: DEFAULTS[layout.type][key], onlive: () => lui.redraw(), ...extra });
}
/** After a bin setting changes: refit an automatic grid, keep every pocket inside the margin. */
function settle(l) {
  if (l.opts.gridAuto) fitGrid(l);
  else l.items.forEach((i) => keepInside(l, i));
}

function settingsPanels(layout, p) {
  const id = layout.id, o = () => layoutById(id).opts;
  const flag = (key, label, w, extra) => toggle({ label, w, k: `opt-${key}`, get: () => o()[key], set: (v) => { o()[key] = v; settle(layoutById(id)); }, ...extra });
  if (layout.type === 'bin') {
    const cur = o();
    return [
      section('size', 'Size', [
        option(layout, 'heightUnits', 'Height units', 'W067', { min: 2, max: 20, step: 1, unit: 'u', help: 'One unit is 7 mm. Taller bins allow deeper pockets.' }),
        el('p', { class: 'readout', 'data-w': 'W069' }, `${cur.gx}×${cur.gy} grid · ${cur.gx * GRID} × ${cur.gy * GRID} mm · ${p.height} mm high`),
        advanced('size-adv', [
          option(layout, 'margin', 'Outer margin', 'W068', { min: 0, max: 20, step: 0.5, help: 'Nothing is cut closer to the edge than this.' }),
          flag('gridAuto', 'Fit the grid to the tools', 'W057', {}),
          !cur.gridAuto && [option(layout, 'gx', 'Grid width', undefined, { min: 1, max: 25, step: 1, unit: 'cells', tag: 'new' }),
            option(layout, 'gy', 'Grid depth', undefined, { min: 1, max: 25, step: 1, unit: 'cells', tag: 'new' })],
        ], 'margin, grid size'),
      ], { open: true, summary: `${cur.gx}×${cur.gy} · ${cur.heightUnits} u` }),
      section('pockets', 'Pockets', [
        option(layout, 'depth', 'Cutout depth', 'W070', { min: 5, max: Math.max(5, maxDepth(cur.heightUnits)), step: 0.25, help: 'For tools with no thickness of their own.' }),
        option(layout, 'clearance', 'Fit clearance', 'W072', { min: 0, max: 5, step: 0.05, help: 'Space around each outline so the tool lifts out.' }),
        advanced('pockets-adv', [
          option(layout, 'chamfer', 'Top chamfer', 'W071', { min: 0, max: 5, step: 0.25, help: 'Bevel on the top edge, at most depth minus 1 mm.' }),
          option(layout, 'padding', 'Padding between pockets', 'W073', { min: 0, max: 10, step: 0.5 }),
        ], 'chamfer, padding'),
      ], { open: true, summary: `${fmt(cur.depth, 2)} mm · ${fmt(cur.clearance, 2)} mm fit` }),
      section('base', 'Base', [
        flag('lip', 'Stacking lip', 'W074'),
        flag('magnets', 'Magnet holes', 'W075'),
        advanced('base-adv', [
          option(layout, 'magnetD', 'Magnet diameter', 'W076', { min: 1, max: 7.6, step: 0.1, tag: 'server' }),
          option(layout, 'magnetDepth', 'Magnet depth', 'W077', { min: 0.5, max: 4, step: 0.1, tag: 'server' }),
          option(layout, 'wall', 'Wall thickness', 'W078', { min: 0.8, max: 4, step: 0.1, tag: 'server' }),
        ], 'magnet size, wall'),
      ], { open: true, summary: `${cur.lip ? 'lip' : 'no lip'} · ${cur.magnets ? 'magnets' : 'no magnets'}` }),
      section('channels', 'Finger channels', [
        el('p', { class: 'muted small' }, 'A scoop that spans several pockets.'),
        el('div', { class: 'row' }, button('+ Add channel', () => addChannel(id), { w: 'W091' }),
          layout.channels.length > 0 && button('Clear all', () => { lui.sel = null; commit(() => { layoutById(id).channels = []; }); }, { class: 'ghost danger', w: 'W097' })),
        el('div', { class: 'row' }, layout.channels.map((c, i) => button(`Channel ${i + 1}`, () => { lui.sel = { kind: 'channel', i }; render(); }, { pressed: lui.sel?.kind === 'channel' && lui.sel.i === i }))),
      ], { summary: `${layout.channels.length}` }),
    ];
  }
  if (layout.type === 'tray')
    return [
      section('pockets', 'Pockets', [
        option(layout, 'toolDepth', 'Pocket depth', 'W119', { min: 1, max: 60, step: 0.5, help: 'One depth for every tool in the tray.' }),
        option(layout, 'clearance', 'Fit clearance', 'W121', { min: 0, max: 5, step: 0.05 }),
        advanced('tray-adv', [
          option(layout, 'minFloor', 'Minimum floor', 'W120', { min: 0, max: 20, step: 0.5 }),
          option(layout, 'web', 'Minimum web between pockets', 'W122', { min: 0, max: 20, step: 0.5 }),
          option(layout, 'margin', 'Lip margin', 'W123', { min: 0, max: 10, step: 0.1 }),
          el('div', { 'data-w': 'W124' }, flag('cellsAuto', 'Smallest bin that fits', undefined, {}),
            !o().cellsAuto && [option(layout, 'cx', 'Cells wide', undefined, { min: 1, max: 6, step: 1, unit: 'cells', tag: 'new' }),
              option(layout, 'cy', 'Cells deep', undefined, { min: 1, max: 6, step: 1, unit: 'cells', tag: 'new' })]),
        ], 'floor, web, margin, size'),
      ], { open: true }),
      section('insert', 'Foam insert for this tray', [
        option(layout, 'foam', 'Foam thickness', 'W129', { min: 1, max: 100, step: 1 }),
        el('p', { class: 'readout' }, o().foam > o().toolDepth ? `${fmt(o().foam - o().toolDepth)} mm of foam stays under each pocket` : 'Foam must be thicker than the pocket'),
        button('Download foam DXF and SVG', () => { const pl = plan(layoutById(id)); download('tray-foam.dxf', dxfFile(pl), 'application/dxf'); download('tray-foam.svg', svgFile(pl), 'image/svg+xml'); },
          { w: 'W130', disabled: o().foam <= o().toolDepth }),
      ], { open: true }),
    ];
  return [section('drawer', 'Drawer and foam', [
    option(layout, 'drawerW', 'Drawer width', 'W110', { min: 20, max: 1200, step: 5 }),
    option(layout, 'drawerH', 'Drawer height', 'W111', { min: 20, max: 1200, step: 5 }),
    option(layout, 'foam', 'Foam thickness', 'W112', { min: 1, max: 100, step: 1 }),
    option(layout, 'clearance', 'Fit clearance', 'W113', { min: 0, max: 5, step: 0.05 }),
    advanced('foam-adv', option(layout, 'web', 'Minimum web between pockets', 'W114', { min: 0, max: 20, step: 0.5 }), 'web'),
  ], { open: true })];
}

function summaryPanel(layout, p) {
  const bad = p.checks.filter((c) => c.level !== 'ok');
  return [
    section('checks', 'Checks', el('ul', { class: 'checks', role: 'status' },
      bad.length ? bad.map((c) => el('li', { class: c.level }, c.text)) : el('li', { class: 'ok' }, 'Everything fits. The server checks watertightness on export.')),
      { open: true, w: 'W080', summary: bad.length ? `${bad.length} to look at` : 'all clear' }),
    layout.type !== 'bin' && section('placed', 'Placed pockets', el('table', { class: 'placed-table' },
      el('thead', {}, el('tr', {}, ['Tool', 'Size mm', 'At', 'Turn'].map((h) => el('th', {}, h)))),
      el('tbody', {}, p.pockets.map((k) => el('tr', {}, el('td', {}, k.tool.name), el('td', {}, `${fmt(k.w)} × ${fmt(k.h)}`), el('td', {}, `${fmt(k.x)}, ${fmt(k.y)}`), el('td', {}, `${k.rot}°`))))),
      { open: true, w: layout.type === 'foam' ? 'W117' : 'W127', summary: layout.type === 'tray' ? `${p.cells.join('×')} cells · ${p.units} u` : `${p.pockets.length} pockets` }),
  ];
}

/* ---- export ---- */

function exportDialog(id) {
  const l = layoutById(id), p = plan(l), blocked = p.checks.some((c) => c.level === 'bad');
  const slug = l.name.toLowerCase().replace(/[^a-z0-9]+/g, '-') || l.type;
  const file = (label, run, w) => button(label, run, { class: 'wide', disabled: blocked, w });
  const stl = () => toast('Prototype: the server builds the STL. No file is made here.');
  const files = l.type === 'bin'
    ? [file('Generate bin and download STL (needs the server)', stl, 'W109 W079'), file('Plan as SVG (1:1)', () => download(`${slug}.svg`, svgFile(p, l.channels), 'image/svg+xml'))]
    : l.type === 'tray'
      ? [file('Plan tray and download STL (needs the server)', stl, 'W126 W128'), file('One SVG per pocket', () => p.pockets.forEach((k, i) => download(`pocket-${i}.svg`, svgFile({ ...p, pockets: [k] }), 'image/svg+xml')), 'W128')]
      : [file('Generate sheet: DXF', () => download(`${slug}.dxf`, dxfFile(p), 'application/dxf'), 'W116 W118'), file('Generate sheet: SVG with 100 mm ruler', () => download(`${slug}.svg`, svgFile(p), 'image/svg+xml'), 'W118')];
  const [route, body] = apiRequest(l);
  dialog(`Export ${l.name}`, [
    el('ul', { class: 'checks' }, p.checks.length ? p.checks.map((c) => el('li', { class: c.level }, c.text)) : el('li', { class: 'ok' }, 'All checks pass.')),
    blocked && el('p', { class: 'error' }, 'Fix the items in red first.'),
    files,
    el('details', {}, el('summary', {}, 'Server request'), el('pre', {}, `${route}\n${JSON.stringify(body, null, 2)}`)),
  ], [{ label: 'Close' }]);
}

/* ---- the screen ---- */

function volumeNote(p) {
  const cut = p.pockets.reduce((s, k) => s + Math.abs(area(k.ring)) * Math.min(k.depth, p.height), 0);
  return `about ${fmt((p.W * p.H * p.height - cut) / 1000, 0)} cm³`;
}

function layoutView(id) {
  const l = layoutById(id);
  if (!l) return el('main', { class: 'page' }, el('p', {}, 'That layout is gone.'), button('Back to the library', () => go('#/library')));
    // tools never placed by hand (demo data, or ticked while this was a tray): set them out side by side
  const loose = l.type === 'bin' ? l.items.filter((i) => !i.x && !i.y && isLive(i.tool)) : [];
  if (loose.length) {
    l.items = l.items.filter((i) => !loose.includes(i));
    loose.forEach((i) => addToLayout(l, i.tool));
  }
  const p = plan(l), mode = lui.view ?? (innerWidth > 1150 ? 'split' : '2d');
  const board = mode !== '3d' && planeCanvas(l);
  lui.redraw = () => board && board.draw();
  const type = (v) => commit(() => {
    const x = layoutById(id);
    x.saved = { ...x.saved, [x.type]: x.opts };
    x.type = v;
    x.opts = x.saved[v] ?? copy(DEFAULTS[v]);
    lui.sel = null;
  });
  const planeTools = l.type === 'bin' && el('div', { class: 'row plane-tools' },
    button('+ Channel', () => addChannel(id), { title: 'Add a finger channel (C)' }),
    el('label', { class: 'inline', 'data-w': 'W058' }, 'Snap', el('select', { 'data-k': 'snap', onchange: (e) => { lui.snap = +e.target.value; render(); } },
      [0, 1, 5].map((v) => el('option', { value: v, selected: lui.snap === v }, v ? `${v} mm` : 'Off')))),
    button('Fit grid', () => commit(() => { const x = layoutById(id); x.opts.gridAuto = true; fitGrid(x); }), { title: 'Size the grid to the tools' }),
    button('Auto-arrange', () => autoArrange(id), { w: 'W081', tag: 'server' }),
    button('New bin', () => { lui.sel = null; commit(() => { const x = layoutById(id); x.items = []; x.channels = []; }); toast('Board cleared.', { label: 'Undo', run: undo }); }, { w: 'W062', class: 'ghost' }),
    button('?', planeHelp, { w: 'W060', class: 'icon ghost', aria: 'Keyboard shortcuts' }));
  return el('main', { class: `editor three ${lui.side ? '' : 'no-side'}` },
    el('div', { class: 'row editor-head' },
      el('input', { class: 'title', value: l.name, 'aria-label': 'Layout name', 'data-k': 'layout-name', 'data-w': 'W064', onchange: (e) => { const v = e.target.value.trim(); if (v) commit(() => { layoutById(id).name = v; }); } }),
      el('span', { class: 'segmented', 'data-w': 'W003', role: 'group', 'aria-label': 'Output' },
        Object.entries(KIND).map(([v, label]) => button(label, () => type(v), { pressed: l.type === v, k: `type-${v}` }))),
      el('span', { class: 'grow' }),
      el('span', { class: 'muted small wide-only', 'data-w': 'W063' }, 'Saved in this browser'),
      button('↶', undo, { disabled: !history.undo.length, title: 'Undo (Ctrl+Z)', w: 'W061', aria: 'Undo', k: 'undo' }),
      button('↷', redo, { disabled: !history.redo.length, title: 'Redo (Ctrl+Shift+Z)', aria: 'Redo', k: 'redo' }),
      button('Export', () => exportDialog(id), { class: 'primary', k: 'export' })),
    toolShelf(l),
    el('section', { class: 'stage' },
      el('div', { class: 'row' },
        el('span', { class: 'segmented' }, [['2d', '2D'], ['split', 'Split'], ['3d', '3D']].map(([v, label]) => button(label, () => { lui.view = v; render(); }, { pressed: mode === v, k: `view-${v}`, class: v === 'split' ? 'wide-only' : undefined }))),
        planeTools),
      el('div', { class: `panes ${mode}` }, board && board.node, mode !== '2d' && view3d(l, p)),
      el('p', { class: 'readout', 'data-w': 'W108' }, `${p.pockets.length} pocket(s) · ${fmt(p.W)} × ${fmt(p.H)} mm${l.type === 'foam' ? '' : ` · ${volumeNote(p)}`} · preview updates as you change`)),
    el('aside', { class: 'inspector', 'data-scroll': 'layout', 'data-w': 'W065' },
      button(lui.side ? 'Hide settings' : 'Settings', () => { lui.side = !lui.side; render(); }, { class: 'ghost side-toggle', k: 'side' }),
      lui.side && [selectionPanel(l), settingsPanels(l, p), summaryPanel(l, p)]));
}

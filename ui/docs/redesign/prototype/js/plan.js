// What a layout cuts: grid fit, depths, packing, checks and the SVG / DXF files. The rules
// follow the server's (backend/crates) closely enough to preview; the server stays the judge.

const GRID = 42;
const maxDepth = (units) => units * 7 - 6.75;

/** The depth a tool is cut to in a bin: its thickness, else the bin's depth, within 5..ceiling. */
function pocketDepth(tool, opts) {
  return Math.min(maxDepth(opts.heightUnits), Math.max(5, tool.thickness ?? opts.depth));
}
const insetOf = (o) => Math.max(o.margin, o.lip ? 2.6 : o.wall);

/** The tools a foam sheet or tray takes: the chosen ones, or every tool when none is chosen. */
function packTools(layout) {
  const chosen = layout.items.filter((i) => isLive(i.tool)).map((i) => toolById(i.tool));
  return chosen.length ? chosen : liveTools();
}

/** Shelf packing with a web between pockets, trying each tool upright and turned. */
function shelfPack(tools, width, height, clearance, web, from) {
  const items = tools.map((tool) => {
    const ring = offset(tool.pts, clearance), b = bbox(ring);
    return { tool, ring, w: b.w, h: b.h };
  }).sort((a, b) => Math.max(b.w, b.h) - Math.max(a.w, a.h));
  let x = from, y = from, row = 0;
  const out = [];
  for (const it of items) {
    const fits = (rot) => (rot ? [it.h, it.w] : [it.w, it.h]);
    let pick = null;
    for (const newRow of [false, true]) {
      const px = newRow ? from : x, py = newRow ? y + row + web : y;
      for (const rot of [0, 90]) {
        const [w, h] = fits(rot);
        if (px + w <= width - from && py + h <= height - from && (!pick || h < pick.h)) pick = { px, py, w, h, rot, newRow };
      }
      if (pick) break;
    }
    if (!pick) return { pockets: out, left: it.tool };
    if (pick.newRow) { y = pick.py; row = 0; }
    out.push({ tool: it.tool, rot: pick.rot, x: pick.px + pick.w / 2, y: pick.py + pick.h / 2, w: pick.w, h: pick.h,
      ring: place(it.ring, pick.px + pick.w / 2, pick.py + pick.h / 2, pick.rot),
      outline: place(it.tool.pts, pick.px + pick.w / 2, pick.py + pick.h / 2, pick.rot) });
    x = pick.px + pick.w + web;
    row = Math.max(row, pick.h);
  }
  return { pockets: out, left: null };
}

/** A tool's finger holes where a placement puts them: they live in its frame and turn with it. */
function placedHoles(tool, item) {
  const b = bbox(tool.pts.map((p) => turnPoint(p, item.rot)));
  return tool.holes.map((c) => {
    const [x, y] = turnPoint([c.x, c.y], item.rot);
    return { ...c, x: x - b.cx + item.x, y: y - b.cy + item.y, rot: c.rot + item.rot };
  });
}

/** Size a bin grid to its placed tools and centre them in it. */
function fitGrid(layout) {
  const o = layout.opts, items = layout.items.filter((i) => isLive(i.tool));
  if (!items.length) return;
  const b = bbox(items.flatMap((i) => [...offset(place(toolById(i.tool).pts, i.x, i.y, i.rot), o.clearance), ...placedHoles(toolById(i.tool), i).flatMap(cutRing)]));
  const need = (span) => Math.max(1, Math.ceil((span + 2 * insetOf(o) + 2 * o.padding + 0.5) / GRID));
  if (o.gridAuto) { o.gx = need(b.w); o.gy = need(b.h); }
  const dx = (o.gx * GRID) / 2 - b.cx, dy = (o.gy * GRID) / 2 - b.cy;
  layout.items.forEach((i) => { i.x += dx; i.y += dy; });
}

/** Add a tool to the right of the others, then fit. */
function addToLayout(layout, toolId) {
  const last = layout.items.map((i) => bbox(place(toolById(i.tool).pts, i.x, i.y, i.rot)));
  const b = bbox(toolById(toolId).pts);
  const x = last.length ? Math.max(...last.map((l) => l.x1)) + b.w / 2 + 6 : 0;
  layout.items.push({ tool: toolId, x, y: last.length ? last[0].cy : 0, rot: 0 });
  if (layout.type === 'bin') fitGrid(layout);
}

/** Keep a placed outline (grown by the clearance) inside the margin. */
function keepInside(layout, item) {
  const o = layout.opts, m = insetOf(o), W = o.gx * GRID, H = o.gy * GRID;
  const b = bbox(offset(place(toolById(item.tool).pts, item.x, item.y, item.rot), o.clearance));
  const nudge = (lo, hi, size) => (hi - lo > size - 2 * m ? size / 2 - (lo + hi) / 2 : clamp(0, m - lo, size - m - hi));
  item.x += nudge(b.x0, b.x1, W);
  item.y += nudge(b.y0, b.y1, H);
}

/** Keep a channel's whole footprint inside the margin, as the server does. */
function keepCut(layout, c) {
  const o = layout.opts, m = insetOf(o), b = bbox(cutRing(c));
  const nudge = (lo, hi, size) => (hi - lo > size - 2 * m ? size / 2 - (lo + hi) / 2 : clamp(0, m - lo, size - m - hi));
  c.x = +(c.x + nudge(b.x0, b.x1, o.gx * GRID)).toFixed(2);
  c.y = +(c.y + nudge(b.y0, b.y1, o.gy * GRID)).toFixed(2);
}

/** Everything a layout cuts, with the checks to read before exporting. */
function plan(layout) {
  const o = layout.opts, checks = [];
  const check = (level, text, tool) => checks.push({ level, text, tool });
  if (layout.type === 'bin') {
    const W = o.gx * GRID, H = o.gy * GRID, m = insetOf(o);
    const pockets = layout.items.filter((i) => isLive(i.tool)).map((i) => {
      const tool = toolById(i.tool), outline = place(tool.pts, i.x, i.y, i.rot);
      return { tool, item: i, outline, ring: offset(outline, o.clearance), depth: pocketDepth(tool, o), holes: placedHoles(tool, i) };
    });
    const ceiling = maxDepth(o.heightUnits);
    if (ceiling < 5) check('bad', `Height ${o.heightUnits} u leaves no room for a 5 mm pocket.`);
    if (W > 25 * GRID || H > 25 * GRID || o.gx * o.gy > 100) check('bad', 'The grid is larger than the generator supports.');
    pockets.forEach((p, k) => {
      const b = bbox(p.ring), name = p.tool.name;
      if (b.x0 < m - 0.05 || b.y0 < m - 0.05 || b.x1 > W - m + 0.05 || b.y1 > H - m + 0.05)
        check('bad', `${name} crosses the outer margin and would be clipped.`, p.tool.id);
      else if (p.holes.length && (({ x0, y0, x1, y1 }) => x0 < m - 0.05 || y0 < m - 0.05 || x1 > W - m + 0.05 || y1 > H - m + 0.05)(bbox(p.holes.flatMap(cutRing))))
        check('warn', `A finger hole of ${name} reaches the margin and is clipped there.`, p.tool.id);
      if ((p.tool.thickness ?? o.depth) > ceiling)
        check('warn', `${name} wants ${fmt(p.tool.thickness ?? o.depth)} mm; this height cuts ${fmt(ceiling, 2)} mm.`, p.tool.id);
      pockets.slice(k + 1).forEach((q) => {
        const wall = gap(p.outline, q.outline) - 2 * o.clearance;
        if (wall <= 0) check('bad', `${name} and ${q.tool.name} overlap.`, p.tool.id);
        else if (wall < Math.max(o.padding, 1.2)) check('warn', `${fmt(wall)} mm wall between ${name} and ${q.tool.name}.`, p.tool.id);
      });
    });
    if (!pockets.length) check('bad', 'Add at least one tool.');
    return { W, H, inset: m, pockets, checks, height: o.heightUnits * 7 };
  }
  const tools = packTools(layout);
  let W = o.drawerW, H = o.drawerH, packed, units = 0, cells = null;
  if (layout.type === 'foam') {
    packed = shelfPack(tools, W, H, o.clearance, o.web, o.web);
  } else {
    units = Math.max(2, Math.ceil((o.toolDepth + o.minFloor) / 7));
    const sizes = [];
    for (let x = 1; x <= 6; x++) for (let y = 1; y <= 6; y++) sizes.push([x, y]);
    sizes.sort((a, b) => a[0] * a[1] - b[0] * b[1] || Math.max(...a) - Math.max(...b));
    for (const [x, y] of o.cellsAuto ? sizes : [[o.cx, o.cy]]) {
      cells = [x, y];
      W = GRID * x - 0.5; H = GRID * y - 0.5;
      packed = shelfPack(tools, W, H, o.clearance, o.web, o.margin);
      if (!packed.left) break;
    }
    if (units > 20) check('bad', `Depth plus floor needs ${units} height units; 20 is the most.`);
    if (o.foam <= o.toolDepth) check('warn', `Foam insert: use foam thicker than the ${fmt(o.toolDepth)} mm pocket.`);
  }
  if (!tools.length) check('bad', 'There are no tools to place.');
  if (packed.left) check('bad', `${packed.left.name} does not fit${layout.type === 'tray' ? ' this bin' : ' the drawer'}.`, packed.left.id);
  const depth = layout.type === 'tray' ? o.toolDepth : Math.max(o.foam - 10, o.foam / 2);
  return { W, H, inset: layout.type === 'foam' ? o.web : o.margin, units, cells, height: layout.type === 'foam' ? o.foam : units * 7, checks,
    pockets: packed.pockets.map((p) => ({ ...p, depth, holes: [] })) };
}

/* ---- files ---- */

const ringsOf = (p) => [p.ring, ...p.holes.map(cutRing)];

/** A 1:1 SVG with a 100 mm ruler under the panel. */
function svgFile(plan, channels = []) {
  const poly = (ring, style) => `<polygon points="${ring.map(([x, y]) => `${fmt(x, 3)},${fmt(y, 3)}`).join(' ')}" ${style}/>`;
  const cut = 'fill="none" stroke="#000" stroke-width="0.3"';
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${plan.W}mm" height="${plan.H + 16}mm" viewBox="0 0 ${plan.W} ${plan.H + 16}">
<rect width="${plan.W}" height="${plan.H}" ${cut}/>
${plan.pockets.flatMap(ringsOf).concat(channels.map(cutRing)).map((r) => poly(r, cut)).join('\n')}
<path d="M5 ${plan.H + 8}h100m-100 -3v6m100 -6v6" ${cut}/><text x="5" y="${plan.H + 14}" font-size="4">100 mm check: print at 100 %</text>
</svg>`;
}

function dxfFile(plan, channels = []) {
  const line = (ring, layer) => ['0', 'LWPOLYLINE', '8', layer, '90', ring.length, '70', '1',
    ...ring.flatMap(([x, y]) => ['10', fmt(x, 4), '20', fmt(plan.H - y, 4)])].join('\n');
  const panel = [[0, 0], [plan.W, 0], [plan.W, plan.H], [0, plan.H]];
  const rings = plan.pockets.flatMap(ringsOf).concat(channels.map(cutRing));
  return ['0', 'SECTION', '2', 'ENTITIES', line(panel, 'panel'), ...rings.map((r) => line(r, 'pocket')), '0', 'ENDSEC', '0', 'EOF', ''].join('\n');
}

/** The request the real app would send for this layout (for the "API request" view). */
function apiRequest(layout) {
  const o = layout.opts, ids = layout.items.map((i) => i.tool);
  if (layout.type === 'foam')
    return ['POST /api/foam/sheet', { drawer_w: o.drawerW, drawer_h: o.drawerH, foam_mm: o.foam, clearance_mm: o.clearance, web_mm: o.web, tool_ids: ids }];
  if (layout.type === 'tray')
    return ['POST /api/tray/manifest', { tool_ids: ids, tool_depth_mm: o.toolDepth, min_floor_mm: o.minFloor, clearance_mm: o.clearance,
      web_mm: o.web, margin_mm: o.margin, ...(o.cellsAuto ? {} : { cells: [o.cx, o.cy] }) }];
  return ['POST /api/bins/layout', { grid_x: o.gx, grid_y: o.gy, height_units: o.heightUnits, cutout_depth: o.depth, clearance: o.clearance,
    cutout_chamfer: o.chamfer, padding: o.padding, margin_mm: o.margin, stacking_lip: o.lip, magnets: o.magnets,
    placements: layout.items.map((i) => ({ tool_id: i.tool, x_mm: +fmt(i.x, 2), y_mm: +fmt(i.y, 2), rotation_deg: +fmt(i.rot, 1) })),
    channels: layout.channels }];
}

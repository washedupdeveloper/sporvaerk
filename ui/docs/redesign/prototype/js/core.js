// Geometry, sample data and the app state. Lengths are millimetres. No DOM in this file.

const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));
const fmt = (v, d = 1) => (Math.round(v * 10 ** d) / 10 ** d).toString();
const dist = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
const rad = (deg) => (deg * Math.PI) / 180;

function bbox(pts) {
  const xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]);
  const x0 = Math.min(...xs), x1 = Math.max(...xs), y0 = Math.min(...ys), y1 = Math.max(...ys);
  return { x0, y0, x1, y1, w: x1 - x0, h: y1 - y0, cx: (x0 + x1) / 2, cy: (y0 + y1) / 2 };
}

function turnPoint([x, y], deg) {
  const c = Math.cos(rad(deg)), s = Math.sin(rad(deg));
  return [x * c - y * s, x * s + y * c];
}

/** Turn about the bounding-box centre, then put that centre at (x, y). */
function place(pts, x, y, rot) {
  const t = pts.map((p) => turnPoint(p, rot)), b = bbox(t);
  return t.map(([px, py]) => [px - b.cx + x, py - b.cy + y]);
}
const centred = (pts) => place(pts, 0, 0, 0);

function area(pts) {
  return pts.reduce((s, [x, y], i) => {
    const [nx, ny] = pts[(i + 1) % pts.length];
    return s + x * ny - nx * y;
  }, 0) / 2;
}

/** Grow a ring by d along its vertex normals (mitre limited). Good enough for a preview. */
function offset(pts, d) {
  if (!d) return pts;
  const s = area(pts) >= 0 ? 1 : -1, n = pts.length;
  const normal = (a, b) => {
    const l = dist(a, b) || 1;
    return [(s * (b[1] - a[1])) / l, (-s * (b[0] - a[0])) / l];
  };
  return pts.map((p, i) => {
    const a = normal(pts[(i + n - 1) % n], p), b = normal(p, pts[(i + 1) % n]);
    const k = d / Math.max(1 + a[0] * b[0] + a[1] * b[1], 0.5);
    return [p[0] + (a[0] + b[0]) * k, p[1] + (a[1] + b[1]) * k];
  });
}

function segmentDistance(p, a, b) {
  const dx = b[0] - a[0], dy = b[1] - a[1], l = dx * dx + dy * dy || 1;
  const t = clamp(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l, 0, 1);
  return dist(p, [a[0] + t * dx, a[1] + t * dy]);
}

function inside(p, ring) {
  let hit = false;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const [xi, yi] = ring[i], [xj, yj] = ring[j];
    if (yi > p[1] !== yj > p[1] && p[0] < ((xj - xi) * (p[1] - yi)) / (yj - yi) + xi) hit = !hit;
  }
  return hit;
}

/** Smallest gap between two outlines; 0 when they cross or one holds the other. */
function gap(a, b) {
  const cross = (o, p, q) => (p[0] - o[0]) * (q[1] - o[1]) - (p[1] - o[1]) * (q[0] - o[0]);
  for (let i = 0; i < a.length; i++)
    for (let j = 0; j < b.length; j++) {
      const p = a[i], q = a[(i + 1) % a.length], r = b[j], t = b[(j + 1) % b.length];
      if (cross(p, q, r) * cross(p, q, t) < 0 && cross(r, t, p) * cross(r, t, q) < 0) return 0;
    }
  if (inside(a[0], b) || inside(b[0], a)) return 0;
  const near = (pts, ring) =>
    Math.min(...pts.map((p) => Math.min(...ring.map((s, i) => segmentDistance(p, s, ring[(i + 1) % ring.length])))));
  return Math.min(near(a, b), near(b, a));
}

function simplify(pts, tol) {
  const run = (p) => {
    if (p.length < 3) return p;
    let at = 0, far = 0;
    for (let i = 1; i < p.length - 1; i++) {
      const d = segmentDistance(p[i], p[0], p[p.length - 1]);
      if (d > far) { far = d; at = i; }
    }
    return far <= tol ? [p[0], p[p.length - 1]] : run(p.slice(0, at + 1)).slice(0, -1).concat(run(p.slice(at)));
  };
  if (pts.length < 8 || tol <= 0) return pts;
  let half = 0;
  pts.forEach((p, i) => { if (dist(pts[0], p) > dist(pts[0], pts[half])) half = i; });
  return run(pts.slice(0, half + 1)).slice(0, -1).concat(run(pts.slice(half).concat([pts[0]])).slice(0, -1));
}

/** The smoothing level 0..1: thin the ring (0.3 to 1.5 mm), then round its corners. */
function smooth(pts, level) {
  if (level <= 0) return pts;
  let ring = simplify(pts, 0.3 + level * 1.2);
  for (let k = 0; k < 2; k++)
    ring = ring.flatMap((p, i) => {
      const q = ring[(i + 1) % ring.length];
      return [[0.8 * p[0] + 0.2 * q[0], 0.8 * p[1] + 0.2 * q[1]], [0.2 * p[0] + 0.8 * q[0], 0.2 * p[1] + 0.8 * q[1]]];
    });
  return simplify(ring, 0.05);
}

/** Average each point with the nearest point of the mirrored ring (mirror axis: vertical centre). */
function symmetrise(pts) {
  const ring = centred(pts), mirror = ring.map(([x, y]) => [-x, y]);
  let off = 0;
  const out = ring.map((p) => {
    let best = mirror[0], d = Infinity;
    mirror.forEach((m, i) => {
      const a = m, b = mirror[(i + 1) % mirror.length];
      const dx = b[0] - a[0], dy = b[1] - a[1];
      const t = clamp(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy || 1), 0, 1);
      const q = [a[0] + t * dx, a[1] + t * dy];
      if (dist(p, q) < d) { d = dist(p, q); best = q; }
    });
    off += d;
    return [(p[0] + best[0]) / 2, (p[1] + best[1]) / 2];
  });
  const size = Math.max(bbox(ring).w, 1);
  return { pts: out, score: clamp(1 - off / out.length / (size / 4), 0, 1) };
}

/** The turn that stands the long axis upright, degrees. */
function straightenAngle(pts) {
  const c = centred(pts);
  let xx = 0, yy = 0, xy = 0;
  c.forEach((p, i) => {
    const q = c[(i + 1) % c.length], w = dist(p, q), x = (p[0] + q[0]) / 2, y = (p[1] + q[1]) / 2;
    xx += w * x * x; yy += w * y * y; xy += w * x * y;
  });
  const major = (Math.atan2(2 * xy, xx - yy) * 90) / Math.PI;
  const turn = 90 - major;
  return turn > 90 ? turn - 180 : turn;
}

/* ---- cuts (finger holes and channels) ---- */

const SHAPES = ['circle', 'cylinder', 'square', 'rectangle', 'stadium', 'rounded_square', 'filleted_rectangle'];
const byRadius = (shape) => ['circle', 'cylinder', 'square'].includes(shape);
const cutSize = (c) => (byRadius(c.shape) ? [c.r * 2, c.r * 2] : [c.w, c.h]);

function cutRing(c) {
  const [w, h] = cutSize(c), round = c.shape === 'circle' || c.shape === 'cylinder';
  const r = round ? c.r : c.shape === 'stadium' ? Math.min(w, h) / 2
    : c.shape === 'rounded_square' ? clamp(c.corner ?? 0.2 * Math.min(w, h), 0, Math.min(w, h) / 2) : 0;
  const local = [];
  [[1, -1, -90], [1, 1, 0], [-1, 1, 90], [-1, -1, 180]].forEach(([sx, sy, from]) => {
    for (let k = 0; k <= (r ? 8 : 0); k++) {
      const a = rad(from + (k * 90) / 8);
      local.push(r ? [sx * (w / 2 - r) + Math.cos(a) * r, sy * (h / 2 - r) + Math.sin(a) * r] : [(sx * w) / 2, (sy * h) / 2]);
    }
  });
  return local.map((p) => turnPoint(p, c.rot || 0)).map(([x, y]) => [x + c.x, y + c.y]);
}

/** Turn a ring to a new shape family without losing its footprint. */
function reshape(cut, shape) {
  const [w, h] = cutSize(cut);
  Object.assign(cut, { shape }, byRadius(shape) ? { r: Math.min(w, h) / 2 } : { w, h });
}

/* ---- samples and state ---- */

const toRing = (s) => s.map((p) => [p[0], p[1]]);
const upright = (pts) => centred(pts.map((p) => turnPoint(p, straightenAngle(pts))));
const SPANNER = [[-7, -62], [-3, -66], [-3, -55], [3, -55], [3, -66], [7, -62], [10, -54], [8, -46], [4, -42], [4, 42],
  [9, 47], [11, 55], [8, 63], [3, 66], [-3, 66], [-8, 63], [-11, 55], [-9, 47], [-4, 42], [-4, -42], [-8, -46], [-10, -54]];
const TAPE = [[-26, -34], [20, -34], [30, -28], [34, -18], [34, 24], [28, 32], [20, 34], [-28, 34], [-34, 28], [-34, -26]];

function sampleShapes() {
  return [upright(toRing(SAMPLES[2])), upright(toRing(SAMPLES[0])), upright(toRing(SAMPLES[1])), centred(SPANNER), centred(TAPE)];
}

const DEFAULTS = {
  bin: { heightUnits: 4, depth: 20, clearance: 1, chamfer: 0, padding: 0, margin: 5, lip: true, magnets: true,
    magnetD: 6, magnetDepth: 2.4, wall: 1.6, gridAuto: true, gx: 2, gy: 2, name: '' },
  tray: { toolDepth: 12, clearance: 0.4, minFloor: 3, web: 5, margin: 2.6, cellsAuto: true, cx: 3, cy: 2, foam: 30 },
  foam: { drawerW: 500, drawerH: 400, foam: 30, clearance: 0.4, web: 5 },
  tool: { thickness: null, stations: [], step: 0.1, axis: 0, smoothed: false, smoothLevel: 0.5 },
  server: { port: 8787, db: 'sporvaerk.db', uiDir: '', models: '', model: 'birefnet-v2', ort: '' },
};
const KIND = { bin: 'Gridfinity bin', tray: 'Gridfinity tray', foam: 'Drawer foam' };
const copy = (v) => JSON.parse(JSON.stringify(v));

function newTool(id, name, pts, extra = {}) {
  return { id, name, pts, holes: [], trashed: false, ...copy(DEFAULTS.tool), ...extra };
}
/** A 44 x 26 mm notch where the outline's first edge crosses the middle of the long side. */
function notchFor(pts) {
  const b = bbox(pts), tall = b.h > b.w, [a, o] = tall ? [1, 0] : [0, 1], mid = tall ? b.cy : b.cx;
  const crossings = pts.flatMap((p, i) => {
    const q = pts[(i + 1) % pts.length];
    return (p[a] - mid) * (q[a] - mid) <= 0 && p[a] !== q[a] ? [p[o] + ((mid - p[a]) / (q[a] - p[a])) * (q[o] - p[o])] : [];
  });
  const edge = Math.min(...crossings);
  return { shape: 'stadium', x: tall ? edge : mid, y: tall ? mid : edge, r: 22, w: 44, h: 26, rot: tall ? 90 : 0,
    depth: null, corner: null };
}
function newLayout(id, type, name, toolIds) {
  return { id, type, name, items: toolIds.map((t) => ({ tool: t, x: 0, y: 0, rot: 0 })), channels: [], opts: copy(DEFAULTS[type]) };
}

function demoState() {
  const [pliers, driver, knife, spanner, tape] = sampleShapes();
  const tools = [
    newTool(1, 'Flush cutters', pliers, { thickness: 14 }),
    newTool(2, 'Precision driver', driver),
    newTool(3, 'Hobby knife', knife),
    newTool(4, 'Spanner 10 mm', spanner, { thickness: 8 }),
    newTool(5, 'Tape measure', tape),
    newTool(6, 'tool 6', centred(TAPE.map(([x, y]) => [x / 2, y / 2])), { trashed: true }),
  ];
  tools[0].holes = [notchFor(pliers)];
  const layouts = [newLayout(10, 'bin', 'Electronics bench', [1, 2]), newLayout(11, 'foam', 'Top drawer', [])];
  return { tools, layouts, server: copy(DEFAULTS.server), seq: 20 };
}

const STORE_KEY = 'sporvaerk-prototype-v1';
let state;
try { state = JSON.parse(localStorage.getItem(STORE_KEY)); } catch { state = null; }
if (!state?.tools) state = demoState();

const history = { undo: [], redo: [], pending: null };
const snapshot = () => JSON.stringify(state);
function persist() {
  try { localStorage.setItem(STORE_KEY, snapshot()); } catch { /* private window: keep it in memory */ }
}
/** A live edit (a drag, a slider): change state now, record one undo step when it ends. */
function live(change) {
  history.pending ??= snapshot();
  change();
}
function done() {
  const before = history.pending;
  history.pending = null;
  if (before === null || before === snapshot()) return false;
  history.undo = history.undo.concat(before).slice(-50);
  history.redo = [];
  persist();
  return true;
}
function commit(change) {
  live(change);
  done();
  render();
}
function step(from, to) {
  if (!history[from].length) return;
  history[to].push(snapshot());
  state = JSON.parse(history[from].pop());
  persist();
  render();
}
const undo = () => step('undo', 'redo');
const redo = () => step('redo', 'undo');

const toolById = (id) => state.tools.find((t) => t.id === id);
const liveTools = () => state.tools.filter((t) => !t.trashed);
const isLive = (id) => toolById(id)?.trashed === false;
const layoutById = (id) => state.layouts.find((l) => l.id === id);

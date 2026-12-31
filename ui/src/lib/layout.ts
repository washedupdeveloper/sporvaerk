// The 2D layout plane's pure rules: the drawing pitch, the grid header the API reported,
// where a tool sits, how a drag or a quarter turn moves it. No size, inset or clearance rule
// lives here — the backend owns those; this only says where the plane draws things.

import type { Cut, Placement, Point } from './api';
import type { ZoomState } from './zoom';

export type { Placement };

/** The Gridfinity pitch in millimetres. The plane's viewBox is the grid in millimetres, so
 *  the pitch only scales the drawing. */
export const GRID_PITCH_MM = 42;

export interface Grid {
  x: number;
  y: number;
}

/** The API's `x-sporvaerk-grid` header ("3x4") as two whole numbers, or null when absent, unreadable or fractional. */
export function parseGrid(grid: string | null | undefined): Grid | null {
  if (!grid) return null;
  const m = /^\s*([0-9]+)\s*x\s*([0-9]+)\s*$/.exec(grid);
  if (!m) return null;
  const x = Number(m[1]);
  const y = Number(m[2]);
  if (!Number.isFinite(x) || !Number.isFinite(y) || x <= 0 || y <= 0) return null;
  return { x, y };
}

/** The bin's size in millimetres on the plane (the grid times its pitch). */
export function gridMm(grid: Grid): { width: number; height: number } {
  return { width: grid.x * GRID_PITCH_MM, height: grid.y * GRID_PITCH_MM };
}

/** The centre of a grid, in millimetres: where a single tool's bin centres its pocket. */
export function gridCentre(grid: Grid): { x: number; y: number } {
  return { x: (grid.x * GRID_PITCH_MM) / 2, y: (grid.y * GRID_PITCH_MM) / 2 };
}

/** A tool outline's bounding box centre in its own frame. */
export function outlineCentre(points: Point[]): { x: number; y: number } {
  if (points.length === 0) return { x: 0, y: 0 };
  let minX = Infinity;
  let maxX = -Infinity;
  let minY = Infinity;
  let maxY = -Infinity;
  for (const p of points) {
    minX = Math.min(minX, p.x);
    maxX = Math.max(maxX, p.x);
    minY = Math.min(minY, p.y);
    maxY = Math.max(maxY, p.y);
  }
  return { x: (minX + maxX) / 2, y: (minY + maxY) / 2 };
}

/** A tool outline drawn on the plane: turned by the placement's rotation about its own centre,
 *  then shifted so the turned outline's bounding box is centred on the placement's centre —
 *  the same rule `placed_pocket` cuts the pocket by, so the drawing lands where the API cut.
 *  A resized placement grows about that centre. */
export function placedPoints(outline: Point[], placement: Placement): Point[] {
  const c = outlineCentre(outline);
  const rad = (placement.rotation_deg * Math.PI) / 180;
  const cos = Math.cos(rad);
  const sin = Math.sin(rad);
  const turned = outline.map((p) => {
    const dx = p.x - c.x;
    const dy = p.y - c.y;
    return { x: dx * cos - dy * sin, y: dx * sin + dy * cos };
  });
  const b = outlineCentre(turned);
  const s = placement.scale ?? 1;
  return turned.map((p) => ({
    x: placement.x_mm + (p.x - b.x) * s,
    y: placement.y_mm + (p.y - b.y) * s,
  }));
}

interface ToolFrame {
  origin: Point;
  rotation: number;
  scale: number;
}

/** A cut resized by `s`: its radius, sides and corners, not its position or depth. */
export function scaleCut(cut: Cut, s: number): Cut {
  if (s === 1) return cut;
  const size = (v: number | null | undefined) => (v == null ? v : v * s);
  return {
    ...cut,
    radius: cut.radius * s,
    width: size(cut.width),
    height: size(cut.height),
    corner_radius: size(cut.corner_radius),
  };
}

function rotatePoint(p: Point, degrees: number): Point {
  const angle = (degrees * Math.PI) / 180;
  const cos = Math.cos(angle);
  const sin = Math.sin(angle);
  return { x: p.x * cos - p.y * sin, y: p.x * sin + p.y * cos };
}

/** Recover the tool origin using a point shared by the original and drawn outlines. */
export function placementFrame(
  outline: Point[],
  placement: Placement,
  drawn = placedPoints(outline, placement),
): ToolFrame {
  const rotation = placement.rotation_deg;
  const scale = placement.scale ?? 1;
  const first = rotatePoint(outline[0] ?? { x: 0, y: 0 }, rotation);
  const at = drawn[0] ?? { x: placement.x_mm, y: placement.y_mm };
  return { origin: { x: at.x - first.x * scale, y: at.y - first.y * scale }, rotation, scale };
}

export function cutOnPlane(cut: Cut, { origin, rotation, scale }: ToolFrame): Cut {
  const at = rotatePoint(cut, rotation);
  return {
    ...scaleCut(cut, scale),
    x: at.x * scale + origin.x,
    y: at.y * scale + origin.y,
    rotation: normaliseDegrees((cut.rotation ?? 0) + rotation),
  };
}

export function cutInToolFrame(cut: Cut, { origin, rotation, scale }: ToolFrame): Cut {
  const at = rotatePoint({ x: cut.x - origin.x, y: cut.y - origin.y }, -rotation);
  return {
    ...scaleCut(cut, 1 / scale),
    x: at.x / scale,
    y: at.y / scale,
    rotation: normaliseDegrees((cut.rotation ?? 0) - rotation),
  };
}

/** The API's cut ring for a placement, moved to where the plane is drawing it: a preview
 *  placement differs from the one the ring was cut for by a turn and a shift, so the ring
 *  turns about its own bounding-box centre and then shifts — the rule the geometry places a
 *  pocket by. */
/** A notable line of an object that can be lined up with another object's line. */
export interface AlignLine {
  axis: 'x' | 'y';
  v: number;
}

/** The alignment lines of a placed shape: its centre, its bounding box edges and any notable
 *  points given (a tool's handles — its finger hole centres). */
export function alignLines(pts: Point[], points: Point[] = []): AlignLine[] {
  if (pts.length === 0) return [];
  let minX = Infinity;
  let maxX = -Infinity;
  let minY = Infinity;
  let maxY = -Infinity;
  for (const p of pts) {
    minX = Math.min(minX, p.x);
    maxX = Math.max(maxX, p.x);
    minY = Math.min(minY, p.y);
    maxY = Math.max(maxY, p.y);
  }
  const xs = [minX, (minX + maxX) / 2, maxX, ...points.map((p) => p.x)];
  const ys = [minY, (minY + maxY) / 2, maxY, ...points.map((p) => p.y)];
  return [
    ...xs.map((v) => ({ axis: 'x' as const, v })),
    ...ys.map((v) => ({ axis: 'y' as const, v })),
  ];
}

/** Snap the dragged shape to the nearest line of the other objects on each axis, within tol mm.
 *  Answers the shift to apply and one guide per snapped axis. */
export function alignSnap(
  mine: AlignLine[],
  targets: AlignLine[],
  tol: number,
): { dx: number; dy: number; guides: AlignLine[] } {
  let dx = 0;
  let dy = 0;
  const guides: AlignLine[] = [];
  for (const axis of ['x', 'y'] as const) {
    let best = 0;
    let found = false;
    let v = 0;
    for (const m of mine) {
      if (m.axis !== axis) continue;
      for (const t of targets) {
        if (t.axis !== axis) continue;
        const d = t.v - m.v;
        if (Math.abs(d) <= tol && (!found || Math.abs(d) < Math.abs(best))) {
          best = d;
          found = true;
          v = t.v;
        }
      }
    }
    if (found) {
      if (axis === 'x') dx = best;
      else dy = best;
      guides.push({ axis, v });
    }
  }
  return { dx, dy, guides };
}

/** Snap an angle to the nearest notable angle (the quarter turns plus the given ones) within
 *  tol degrees. */
export function snapAngleTo(angle: number, notable: number[], tol = 6): number {
  let best = Infinity;
  let out = angle;
  for (const a of [...notable, 0, 90, 180, 270]) {
    const d = ((a - angle + 540) % 360) - 180;
    if (Math.abs(d) <= tol && Math.abs(d) < Math.abs(best)) {
      best = d;
      out = normaliseDegrees(a);
    }
  }
  return out;
}

/** A point of the tool outline in the layout frame: the same transform placedPoints applies. */
export function placedPoint(pt: Point, outline: Point[], p: Placement): Point {
  const c = outlineCentre(outline);
  const rad = (p.rotation_deg * Math.PI) / 180;
  const cos = Math.cos(rad);
  const sin = Math.sin(rad);
  const turned = outline.map((q) => ({
    x: (q.x - c.x) * cos - (q.y - c.y) * sin,
    y: (q.x - c.x) * sin + (q.y - c.y) * cos,
  }));
  const b = outlineCentre(turned);
  const dx = pt.x - c.x;
  const dy = pt.y - c.y;
  const s = p.scale ?? 1;
  return {
    x: p.x_mm + (dx * cos - dy * sin - b.x) * s,
    y: p.y_mm + (dx * sin + dy * cos - b.y) * s,
  };
}

export function ringAt(ring: Point[], from: Placement, to: Placement): Point[] {
  if (ring.length === 0) return ring;
  const dRot = normaliseDegrees(to.rotation_deg - from.rotation_deg);
  const dx = to.x_mm - from.x_mm;
  const dy = to.y_mm - from.y_mm;
  const s = (to.scale ?? 1) / (from.scale ?? 1);
  if (dRot === 0 && dx === 0 && dy === 0 && s === 1) return ring;
  let pts = ring;
  if (dRot !== 0 || s !== 1) {
    const c = outlineCentre(ring);
    const rad = (dRot * Math.PI) / 180;
    const cos = Math.cos(rad);
    const sin = Math.sin(rad);
    pts = pts.map((p) => {
      const x = p.x - c.x;
      const y = p.y - c.y;
      return { x: c.x + (x * cos - y * sin) * s, y: c.y + (x * sin + y * cos) * s };
    });
  }
  if (dx !== 0 || dy !== 0) pts = pts.map((p) => ({ x: p.x + dx, y: p.y + dy }));
  return pts;
}

/** Whether two closed rings overlap: an edge of one crosses the other's, or one lies inside
 *  the other. Touching counts as overlapping (a shared edge or vertex). */
export function ringsOverlap(a: Point[], b: Point[]): boolean {
  if (a.length < 3 || b.length < 3) return false;
  for (let i = 0; i < a.length; i++) {
    const p1 = a[i];
    const p2 = a[(i + 1) % a.length];
    for (let j = 0; j < b.length; j++) {
      const q1 = b[j];
      const q2 = b[(j + 1) % b.length];
      if (segmentsCross(p1, p2, q1, q2)) return true;
    }
  }
  return pointInRing(a[0], b) || pointInRing(b[0], a);
}

function cross(o: Point, a: Point, b: Point): number {
  return (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
}

/** Two segments cross or touch. */
function segmentsCross(p1: Point, p2: Point, q1: Point, q2: Point): boolean {
  const d1 = cross(q1, q2, p1);
  const d2 = cross(q1, q2, p2);
  const d3 = cross(p1, p2, q1);
  const d4 = cross(p1, p2, q2);
  if (((d1 > 0 && d2 < 0) || (d1 < 0 && d2 > 0)) && ((d3 > 0 && d4 < 0) || (d3 < 0 && d4 > 0))) {
    return true;
  }
  const on = (a: Point, b: Point, p: Point) =>
    Math.min(a.x, b.x) - 1e-9 <= p.x &&
    p.x <= Math.max(a.x, b.x) + 1e-9 &&
    Math.min(a.y, b.y) - 1e-9 <= p.y &&
    p.y <= Math.max(a.y, b.y) + 1e-9;
  if (Math.abs(d1) < 1e-9 && on(q1, q2, p1)) return true;
  if (Math.abs(d2) < 1e-9 && on(q1, q2, p2)) return true;
  if (Math.abs(d3) < 1e-9 && on(p1, p2, q1)) return true;
  if (Math.abs(d4) < 1e-9 && on(p1, p2, q2)) return true;
  return false;
}

/** Ray casting: whether a point is inside a closed ring. */
export function pointInRing(p: Point, ring: Point[]): boolean {
  let inside = false;
  for (let i = 0; i < ring.length; i++) {
    const a = ring[i];
    const b = ring[(i + 1) % ring.length];
    if (a.y > p.y !== b.y > p.y) {
      const x = a.x + ((p.y - a.y) / (b.y - a.y)) * (b.x - a.x);
      if (x > p.x) inside = !inside;
    }
  }
  return inside;
}

/** A ring shifted by a drag delta, mm. */
export function translateRing(ring: Point[], dx: number, dy: number): Point[] {
  if (dx === 0 && dy === 0) return ring;
  return ring.map((p) => ({ x: p.x + dx, y: p.y + dy }));
}

/** A normalised angle in [0, 360). */
export function normaliseDegrees(deg: number): number {
  return ((deg % 360) + 360) % 360;
}

/** The snap window in degrees: within this of a quarter turn a dragged turn lands on it. Two
 *  degrees, so a small turn (3, 4, 5 degrees) is reachable without Shift. */
export const TURN_SNAP_DEG = 2;

/** Snap a turn to the nearest quarter turn (0, 90, 180, 270) when it is within `toleranceDeg`
 *  of it; outside the window the angle is kept. Always normalised into [0, 360). */
export function snapTurn(deg: number, toleranceDeg = TURN_SNAP_DEG): number {
  const q = normaliseDegrees(deg);
  const target = normaliseDegrees(Math.round(q / 90) * 90);
  const diff = Math.abs(q - target);
  const gap = Math.min(diff, 360 - diff);
  return gap <= toleranceDeg ? target : Math.round(q * 100) / 100;
}

/** Half the drawn bounding box of an outline at a rotation: the room a placement needs around
 *  its centre so the whole outline stays on the board, at any angle. */
export function halfExtent(
  outline: Point[],
  rotationDeg: number,
  scale = 1,
): { x: number; y: number } {
  if (outline.length === 0) return { x: 0, y: 0 };
  const c = outlineCentre(outline);
  const rad = (rotationDeg * Math.PI) / 180;
  const cos = Math.cos(rad);
  const sin = Math.sin(rad);
  let maxX = 0;
  let maxY = 0;
  for (const p of outline) {
    const dx = p.x - c.x;
    const dy = p.y - c.y;
    maxX = Math.max(maxX, Math.abs(dx * cos - dy * sin));
    maxY = Math.max(maxY, Math.abs(dx * sin + dy * cos));
  }
  return { x: round(maxX * scale), y: round(maxY * scale) };
}

/** The pocket keep-out the API reported: the grid shrunk by the wall/lip inset it cut
 *  with, in millimetres. The inset is the API's number, never re-derived here. */
export interface Interior {
  minX: number;
  minY: number;
  maxX: number;
  maxY: number;
}

/** The shift that puts a dropped box on the grid: an edge within half a step of a line lands
 *  flush on it, else the near edge goes a whole number of steps from where the grid starts
 *  (`lines[0]`). */
export function snapShift(lo: number, hi: number, lines: number[], step: number): number {
  if (!(step > 0)) return 0;
  const near = lines.flatMap((l) => [l - lo, l - hi]).sort((a, b) => Math.abs(a) - Math.abs(b))[0];
  if (Math.abs(near) <= step / 2) return near;
  return lines[0] + Math.round((lo - lines[0]) / step) * step - lo;
}

/** The interior a pocket must stay inside: the grid shrunk by `insetMm` on every side. */
export function interiorBounds(grid: Grid, insetMm: number): Interior {
  const { width, height } = gridMm(grid);
  return { minX: insetMm, minY: insetMm, maxX: width - insetMm, maxY: height - insetMm };
}

/** The interior the API's answer clipped to, in the layout frame, from its
 *  `x-sporvaerk-interior-mm` header (`minX:minY:maxX:maxY`); null when absent or malformed. */
export function parseInterior(raw: string | null | undefined): Interior | null {
  if (!raw) return null;
  const parts = raw.split(':').map(Number);
  if (parts.length !== 4 || parts.some((v) => !Number.isFinite(v))) return null;
  const [minX, minY, maxX, maxY] = parts;
  if (maxX <= minX || maxY <= minY) return null;
  return { minX, minY, maxX, maxY };
}

function atX(a: Point, b: Point, x: number): Point {
  if (b.x === a.x) return { x, y: a.y };
  return { x, y: a.y + ((b.y - a.y) * (x - a.x)) / (b.x - a.x) };
}

function atY(a: Point, b: Point, y: number): Point {
  if (b.y === a.y) return { x: a.x, y };
  return { x: a.x + ((b.x - a.x) * (y - a.y)) / (b.y - a.y), y };
}

/** Clip a ring to the interior rect (Sutherland–Hodgman against the four edges): the polygon
 *  the geometry cuts. Empty when nothing of the ring is inside; a ring already inside comes
 *  back untouched (the same points, in order). */
export function clipToInterior(points: Point[], r: Interior): Point[] {
  const inside: Array<(p: Point) => boolean> = [
    (p) => p.x >= r.minX,
    (p) => p.x <= r.maxX,
    (p) => p.y >= r.minY,
    (p) => p.y <= r.maxY,
  ];
  const cross: Array<(a: Point, b: Point) => Point> = [
    (a, b) => atX(a, b, r.minX),
    (a, b) => atX(a, b, r.maxX),
    (a, b) => atY(a, b, r.minY),
    (a, b) => atY(a, b, r.maxY),
  ];
  let ring = points;
  for (let e = 0; e < 4 && ring.length > 0; e++) {
    const isIn = inside[e];
    const cut = cross[e];
    const next: Point[] = [];
    for (let i = 0; i < ring.length; i++) {
      const cur = ring[i];
      const prev = ring[(i + ring.length - 1) % ring.length];
      const curIn = isIn(cur);
      const prevIn = isIn(prev);
      if (curIn) {
        if (!prevIn) next.push(cut(prev, cur));
        next.push(cur);
      } else if (prevIn) {
        next.push(cut(prev, cur));
      }
    }
    ring = next;
  }
  return ring;
}

/** The area a ring encloses, mm² (shoelace, absolute). */
export function polygonArea(points: Point[]): number {
  let s = 0;
  for (let i = 0; i < points.length; i++) {
    const a = points[i];
    const b = points[(i + 1) % points.length];
    s += a.x * b.y - b.x * a.y;
  }
  return Math.abs(s) / 2;
}

/** Keep a placement inside the area the pockets may occupy: the grid shrunk by the inset
 *  the API reported (0 reproduces the plain board clamp). A tool larger than the interior
 *  is centred on that axis. */
export function clampPlacement(
  p: Placement,
  grid: Grid,
  outline: Point[] = [],
  insetMm = 0,
): Placement {
  const b = interiorBounds(grid, insetMm);
  const half = halfExtent(outline, p.rotation_deg, p.scale);
  const w = b.maxX - b.minX;
  const h = b.maxY - b.minY;
  const loX = b.minX + Math.min(half.x, w / 2);
  const hiX = b.maxX - Math.min(half.x, w / 2);
  const loY = b.minY + Math.min(half.y, h / 2);
  const hiY = b.maxY - Math.min(half.y, h / 2);
  return {
    ...p,
    x_mm: round(Math.min(Math.max(p.x_mm, loX), hiX)),
    y_mm: round(Math.min(Math.max(p.y_mm, loY), hiY)),
  };
}

/** Turn a placement by `delta` degrees (a quarter turn's step is 90), kept on the board. */
export function turnPlacement(
  p: Placement,
  delta = 90,
  grid?: Grid,
  outline: Point[] = [],
  insetMm = 0,
): Placement {
  const turned = { ...p, rotation_deg: normaliseDegrees(p.rotation_deg + delta) };
  return grid ? clampPlacement(turned, grid, outline, insetMm) : turned;
}

/** Move a placement by a drag delta in millimetres, clamped so the outline stays on the
 *  board (the plane never lets a tool be dragged off the grid). */
export function dragPlacement(
  p: Placement,
  dxMm: number,
  dyMm: number,
  grid: Grid,
  outline: Point[] = [],
  insetMm = 0,
): Placement {
  return clampPlacement({ ...p, x_mm: p.x_mm + dxMm, y_mm: p.y_mm + dyMm }, grid, outline, insetMm);
}

/** Clamp every placement one at a time, leaving one that already fits identical. */
export function clampPlacements(
  placements: Placement[],
  grid: Grid,
  outlines: Map<number, Point[]>,
  insetMm: number,
): Placement[] {
  return placements.map((p) =>
    clampPlacement(p, grid, outlines.get(p.tool_id) ?? [], insetMm),
  );
}

/** The API's `x-sporvaerk-inset-mm` header as a non-negative number, or null. */
export function parseInset(header: string | null | undefined): number | null {
  if (!header || header.trim() === '') return null;
  const v = Number(header);
  return Number.isFinite(v) && v >= 0 ? v : null;
}

/** The API's `x-sporvaerk-placements` header (`id:x:y:rot,…`) in input order, or null when
 *  empty or malformed — a caller keeps what it has rather than adopting an empty list. */
export function parsePlacements(header: string | null | undefined): Placement[] | null {
  if (!header || header.trim() === '') return null;
  const out: Placement[] = [];
  for (const part of header.split(',')) {
    const f = part.split(':').map(Number);
    if (f.length !== 4 || f.some((v) => !Number.isFinite(v))) return null;
    out.push({ tool_id: f[0], x_mm: f[1], y_mm: f[2], rotation_deg: f[3] });
  }
  return out.length === 0 ? null : out;
}

function round(v: number): number {
  return Math.round(v * 100) / 100;
}

/** The plane's base box in millimetres: the bin plus the margin its handles need. */
export interface PlaneBox {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** The SVG viewBox of a zoomed plane: the part of the base box the zoom shows. The plane's
 *  zoom is the trace editor's ZoomState measured in millimetres over the base box — 1 is the
 *  fit view, and `tx`/`ty` slide the content inside it. */
export function planeViewBox(v: ZoomState, box: PlaneBox): string {
  const x = box.x - v.tx / v.scale;
  const y = box.y - v.ty / v.scale;
  return `${x} ${y} ${box.w / v.scale} ${box.h / v.scale}`;
}

/** Where a point of the plane (mm) sits in the unzoomed box: the anchor `zoomAbout` takes. */
export function planeAnchor(v: ZoomState, box: PlaneBox, p: Point): Point {
  return { x: (p.x - box.x) * v.scale + v.tx, y: (p.y - box.y) * v.scale + v.ty };
}

/** Pan by a pointer drag in screen pixels, unbounded, so the plane stays under the pointer.
 *  `pxPerMm` is the screen matrix's scale at the current zoom. */
export function panPlane(v: ZoomState, dx: number, dy: number, pxPerMm: number): ZoomState {
  const k = v.scale / pxPerMm;
  return { scale: v.scale, tx: v.tx + dx * k, ty: v.ty + dy * k };
}

/** The element a pointer is over on the layout plane, as the press would hit it. */
export type PlaneTarget = 'pocket' | 'rotate' | 'remove' | 'reset' | 'channel' | null;

/** The cursor that names what a press here would do: grab over a pocket, pointer over its
 *  handles, grabbing while a drag runs, default off them or while the bin generates. */
export function planeCursor(
  target: PlaneTarget,
  dragging: boolean,
  busy: boolean,
): 'grab' | 'grabbing' | 'pointer' | 'default' {
  if (dragging) return 'grabbing';
  if (busy) return 'default';
  if (target === 'pocket' || target === 'channel') return 'grab';
  if (target === 'rotate' || target === 'remove' || target === 'reset') return 'pointer';
  return 'default';
}

/** A channel's footprint half-extent (x, y) — the same rule as the Rust `Cut::half_extents`:
 *  radius for a volumetric shape (circle, cylinder) and half the rotated sides otherwise
 *  (sides defaulting to twice the radius). */
export function channelHalfExtent(cut: Cut): { x: number; y: number } {
  if (cut.shape === 'circle' || cut.shape === 'cylinder') {
    return { x: cut.radius, y: cut.radius };
  }
  // a square is cut from its radius alone, but it still turns
  const square = cut.shape === 'square';
  const w = !square && cut.width && cut.width > 0 ? cut.width : cut.radius * 2;
  const h = !square && cut.height && cut.height > 0 ? cut.height : cut.radius * 2;
  const r = ((cut.rotation ?? 0) * Math.PI) / 180;
  const c = Math.abs(Math.cos(r));
  const s = Math.abs(Math.sin(r));
  return {
    x: round((w / 2) * c + (h / 2) * s),
    y: round((w / 2) * s + (h / 2) * c),
  };
}

/** The channel-centre bounds the API applies: the interior inset shrunk by the channel's
 *  half-extent (`lo = inset + half`, `hi = edge - inset - half`). `lo > hi` means the channel
 *  is larger than the keep-out and sits centred. */
export function channelCentreBounds(
  cut: Cut,
  grid: Grid,
  insetMm: number,
  size: { width: number; height: number } = gridMm(grid),
): { loX: number; hiX: number; loY: number; hiY: number } {
  const half = channelHalfExtent(cut);
  return {
    loX: insetMm + half.x,
    hiX: size.width - insetMm - half.x,
    loY: insetMm + half.y,
    hiY: size.height - insetMm - half.y,
  };
}

function clampAxis(v: number, lo: number, hi: number): number {
  return lo > hi ? round((lo + hi) / 2) : round(Math.min(Math.max(v, lo), hi));
}

/** Clamp a channel's centre into the keep-out (the API's rule; a too-large channel is centred). */
export function clampChannelCentre(cut: Cut, grid: Grid, insetMm: number): Cut {
  const b = channelCentreBounds(cut, grid, insetMm);
  return { ...cut, x: clampAxis(cut.x, b.loX, b.hiX), y: clampAxis(cut.y, b.loY, b.hiY) };
}

/** Snap a channel's centre to the Snap step (0 = off) and then clamp: the clamp has the last word. */
export function snapChannelCentre(cut: Cut, grid: Grid, insetMm: number, step: number): Cut {
  return clampChannelCentre(snapCutCentre(cut, step), grid, insetMm);
}

export function snapCutCentre(cut: Cut, step: number): Cut {
  return step > 0
    ? { ...cut, x: Math.round(cut.x / step) * step, y: Math.round(cut.y / step) * step }
    : cut;
}

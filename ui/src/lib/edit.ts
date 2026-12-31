// Pure outline point editing: move, insert and remove vertices of a closed ring, and the
// nearest-edge lookup the "add a point" click uses. No DOM, so vitest settles it in node.
import type { Point } from './api';
import { bounds, transformPoint, type Transform } from './selection';

/** The fewest vertices a ring may keep: two points are a segment, not an outline. */
export const MIN_OUTLINE_POINTS = 3;

/** A copy of `points` with vertex `index` moved to `to` (clamped to the box when given). */
export function movePoint(
  points: Point[],
  index: number,
  to: Point,
  box?: { width: number; height: number },
): Point[] {
  if (index < 0 || index >= points.length) return points.slice();
  const p = box
    ? {
        x: Math.min(Math.max(to.x, 0), box.width),
        y: Math.min(Math.max(to.y, 0), box.height),
      }
    : { x: to.x, y: to.y };
  const next = points.slice();
  next[index] = p;
  return next;
}

/** Insert `at` on edge `edge` (vertex `edge` → vertex `edge + 1`, wrapping), as the new vertex. */
export function insertPointOnEdge(points: Point[], edge: number, at: Point): Point[] {
  const n = points.length;
  if (n === 0) return [at];
  const e = ((edge % n) + n) % n;
  const next = points.slice();
  next.splice(e + 1, 0, { x: at.x, y: at.y });
  return next;
}

/** Remove vertex `index`: null when the ring would fall below `MIN_OUTLINE_POINTS`. */
export function deletePoint(points: Point[], index: number): Point[] | null {
  if (points.length <= MIN_OUTLINE_POINTS) return null;
  if (index < 0 || index >= points.length) return null;
  const next = points.slice();
  next.splice(index, 1);
  return next;
}

/** The closest point on segment `a`→`b` to `p`, and its parameter t in 0..1. */
export function closestOnSegment(a: Point, b: Point, p: Point): { point: Point; t: number } {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const len2 = dx * dx + dy * dy;
  const t = len2 === 0 ? 0 : Math.min(1, Math.max(0, ((p.x - a.x) * dx + (p.y - a.y) * dy) / len2));
  return { point: { x: a.x + dx * t, y: a.y + dy * t }, t };
}

/**
 * The edge of the closed ring closest to `at`: the edge index (vertex `edge` → `edge + 1`),
 * the point on that edge and the distance to it. Null for an empty ring.
 */
export function nearestEdge(
  points: Point[],
  at: Point,
): { edge: number; point: Point; distance: number } | null {
  if (points.length === 0) return null;
  let best: { edge: number; point: Point; distance: number } | null = null;
  for (let i = 0; i < points.length; i += 1) {
    const a = points[i];
    const b = points[(i + 1) % points.length];
    const { point } = closestOnSegment(a, b, at);
    const distance = Math.hypot(point.x - at.x, point.y - at.y);
    if (best === null || distance < best.distance) best = { edge: i, point, distance };
  }
  return best;
}

/** Smallest index whose vertex lies within `radius` of `at`, or null. */
export function vertexAt(points: Point[], at: Point, radius: number): number | null {
  let best: number | null = null;
  let bestDistance = radius;
  points.forEach((p, i) => {
    const d = Math.hypot(p.x - at.x, p.y - at.y);
    if (d <= bestDistance) {
      best = i;
      bestDistance = d;
    }
  });
  return best;
}

/**
 * What a press on the ring means. A midpoint dot within `dotReach` inserts at that midpoint,
 * and a vertex within `vertexReach` grabs that vertex; when both are in reach the nearer one
 * wins, so a press on a dot inserts there while a press on the vertex still moves it. With no
 * dot reach a vertex always wins (moving the point you pressed is the reversible intent).
 * Otherwise the nearest edge within `edgeReach` takes an insert at the closest point on it.
 * Away from the ring → null (the view pans).
 */
export type PressTarget =
  | { kind: 'vertex'; index: number }
  | { kind: 'midpoint'; index: number; at: Point }
  | { kind: 'edge'; index: number; at: Point };

export function pressTarget(
  points: Point[],
  at: Point,
  vertexReach: number,
  edgeReach: number,
  dotReach = 0,
): PressTarget | null {
  // nearest vertex inside its reach
  let vIndex: number | null = null;
  let vDist = Infinity;
  points.forEach((q, i) => {
    const d = Math.hypot(q.x - at.x, q.y - at.y);
    if (d <= vertexReach && d < vDist) {
      vIndex = i;
      vDist = d;
    }
  });
  // nearest edge midpoint inside the dot reach
  let mDots: Point[] = [];
  let mIndex: number | null = null;
  let mDist = Infinity;
  if (dotReach > 0) {
    mDots = midpoints(points);
    mDots.forEach((q, i) => {
      const d = Math.hypot(q.x - at.x, q.y - at.y);
      if (d <= dotReach && d < mDist) {
        mIndex = i;
        mDist = d;
      }
    });
  }
  if (mIndex !== null && (vIndex === null || mDist < vDist)) {
    return { kind: 'midpoint', index: mIndex, at: mDots[mIndex] };
  }
  if (vIndex !== null) return { kind: 'vertex', index: vIndex };
  const e = nearestEdge(points, at);
  if (!e || e.distance > edgeReach) return null;
  return { kind: 'edge', index: e.edge, at: e.point };
}

/**
 * The midpoint of every edge of the closed ring (`i` is the midpoint of vertex `i` →
 * vertex `i + 1`, wrapping). The Edit-mode suggestion dots sit on these.
 */
export function midpoints(points: Point[]): Point[] {
  const n = points.length;
  if (n === 0) return [];
  const out: Point[] = [];
  for (let i = 0; i < n; i += 1) {
    const a = points[i];
    const b = points[(i + 1) % n];
    out.push({ x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 });
  }
  return out;
}

/**
 * The cursor that names what a press here will do: the grabbing hand over a vertex (drag the
 * point), the add cursor over an edge midpoint dot or the ring (a point goes there), the
 * closed hand while a drag runs, the pointer over a vertex in Remove mode, and the plain
 * arrow anywhere else — empty canvas still pans on press, but the hand is reserved for a
 * point so hovering one is unambiguous. It reads the same hit test a press uses.
 */
export function editCursor(
  target: PressTarget | null,
  mode: 'edit' | 'remove',
  dragging: boolean,
): 'grab' | 'grabbing' | 'copy' | 'pointer' | 'default' {
  if (dragging) return 'grabbing';
  if (!target) return 'default';
  if (target.kind === 'vertex') return mode === 'remove' ? 'pointer' : 'grab';
  if (mode === 'remove') return 'default';
  return 'copy';
}

const ORIGIN = { x: 0, y: 0 };

/** The box round the picked vertices, itself turned by `deg`: its corners, centre, and a point
 *  `lift` above its top edge for the turn handle. Null when nothing is picked. */
export function pickedBox(points: Point[], picked: Set<number>, deg: number, lift: number) {
  const level = points.filter((_, i) => picked.has(i)).map((p) => transformPoint(p, ORIGIN, { deg: -deg }));
  if (level.length === 0) return null;
  const b = bounds(level);
  const at = (x: number, y: number) => transformPoint({ x, y }, ORIGIN, { deg });
  const midX = (b.minX + b.maxX) / 2;
  return {
    corners: [at(b.minX, b.minY), at(b.maxX, b.minY), at(b.maxX, b.maxY), at(b.minX, b.maxY)],
    centre: at(midX, (b.minY + b.maxY) / 2),
    handle: at(midX, b.minY - lift),
    holds: (p: Point) => {
      const q = transformPoint(p, ORIGIN, { deg: -deg });
      return q.x >= b.minX && q.x <= b.maxX && q.y >= b.minY && q.y <= b.maxY;
    },
  };
}

/** The picked vertices moved and turned together about `centre`; the rest stay. */
export function transformPicked(
  points: Point[],
  picked: Set<number>,
  centre: Point,
  change: Transform,
): Point[] {
  return points.map((p, i) => (picked.has(i) ? transformPoint(p, centre, change) : p));
}

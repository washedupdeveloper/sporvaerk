import { describe, expect, it } from 'vitest';
import type { Point } from './api';
import { pickedBox, transformPicked,
  MIN_OUTLINE_POINTS,
  closestOnSegment,
  deletePoint,
  insertPointOnEdge,
  movePoint,
  midpoints,
  nearestEdge,
  pressTarget,
  vertexAt,
  editCursor,
} from './edit';

const rect: Point[] = [
  { x: 0, y: 0 },
  { x: 10, y: 0 },
  { x: 10, y: 10 },
  { x: 0, y: 10 },
];

describe('movePoint', () => {
  it('moves one vertex and keeps the rest, as a new array', () => {
    const next = movePoint(rect, 1, { x: 12, y: -1 });
    expect(next[1]).toEqual({ x: 12, y: -1 });
    expect(next).toHaveLength(4);
    expect(next[0]).toEqual(rect[0]);
    expect(rect[1]).toEqual({ x: 10, y: 0 });
  });

  it('clamps to the box when one is given', () => {
    const next = movePoint(rect, 2, { x: 99, y: -5 }, { width: 20, height: 15 });
    expect(next[2]).toEqual({ x: 20, y: 0 });
  });

  it('ignores an out-of-range index', () => {
    expect(movePoint(rect, 9, { x: 1, y: 1 })).toEqual(rect);
    expect(movePoint(rect, -1, { x: 1, y: 1 })).toEqual(rect);
  });
});


describe('insertPointOnEdge', () => {
  it('inserts after the edge start vertex, so the ring order is kept', () => {
    const next = insertPointOnEdge(rect, 0, { x: 5, y: 0 });
    expect(next).toHaveLength(5);
    expect(next[0]).toEqual({ x: 0, y: 0 });
    expect(next[1]).toEqual({ x: 5, y: 0 });
    expect(next[2]).toEqual({ x: 10, y: 0 });
  });

  it('wraps the closing edge (last vertex to first)', () => {
    const next = insertPointOnEdge(rect, 3, { x: 0, y: 5 });
    expect(next).toHaveLength(5);
    expect(next[4]).toEqual({ x: 0, y: 5 });
    const neg = insertPointOnEdge(rect, -1, { x: 0, y: 5 });
    expect(neg).toEqual(next);
  });

  it('rejects an edge index past the ring', () => {
    const next = insertPointOnEdge(rect, 4, { x: 1, y: 1 });
    expect(next).toHaveLength(5);
    expect(next[1]).toEqual({ x: 1, y: 1 });
  });
});

describe('deletePoint', () => {
  it('removes one vertex', () => {
    const next = deletePoint(rect, 0);
    expect(next).toEqual([
      { x: 10, y: 0 },
      { x: 10, y: 10 },
      { x: 0, y: 10 },
    ]);
  });

  it('refuses to drop below the minimum ring', () => {
    const tri: Point[] = [
      { x: 0, y: 0 },
      { x: 4, y: 0 },
      { x: 0, y: 4 },
    ];
    expect(MIN_OUTLINE_POINTS).toBe(3);
    expect(deletePoint(tri, 0)).toBe(null);
    expect(deletePoint(rect, 9)).toBe(null);
  });
});

describe('closestOnSegment and nearestEdge', () => {
  it('projects a point onto the segment, clamped to its ends', () => {
    expect(closestOnSegment({ x: 0, y: 0 }, { x: 10, y: 0 }, { x: 4, y: 3 })).toEqual({
      point: { x: 4, y: 0 },
      t: 0.4,
    });
    expect(closestOnSegment({ x: 0, y: 0 }, { x: 10, y: 0 }, { x: -5, y: 3 }).point).toEqual({
      x: 0,
      y: 0,
    });
  });

  it('finds the edge nearest to a click, wrapping to the closing edge', () => {
    const hit = nearestEdge(rect, { x: 1, y: 11 });
    expect(hit?.edge).toBe(2);
    expect(hit?.point.x).toBeCloseTo(1, 6);
    expect(hit?.point.y).toBeCloseTo(10, 6);
    expect(hit?.distance).toBeCloseTo(1, 6);
    const closing = nearestEdge(rect, { x: -2, y: 5 });
    expect(closing?.edge).toBe(3);
    expect(closing?.point).toEqual({ x: 0, y: 5 });
  });

  it('is null for an empty ring', () => {
    expect(nearestEdge([], { x: 0, y: 0 })).toBe(null);
  });
});

describe('vertexAt', () => {
  it('finds the vertex within the radius, nearest first, else null', () => {
    expect(vertexAt(rect, { x: 10.5, y: 0.5 }, 2)).toBe(1);
    expect(vertexAt(rect, { x: 5, y: 5 }, 2)).toBe(null);
  });
});

describe('pressTarget', () => {
  // a 10 x 10 square: vertices at the corners, edges 10 long
  it('a press within the vertex reach grabs that vertex', () => {
    const t = pressTarget(rect, { x: 0.5, y: 0.5 }, 2, 1.5);
    expect(t).toEqual({ kind: 'vertex', index: 0 });
  });

  it('a vertex wins over a nearer edge', () => {
    // right beside vertex 0 (0,0) on the bottom edge: vertex reach wins even though the edge is close
    const t = pressTarget(rect, { x: 1.5, y: 0 }, 2, 1.5);
    expect(t?.kind).toBe('vertex');
    expect(t?.kind === 'vertex' && t.index).toBe(0);
  });

  it('a press on an edge away from any vertex inserts there', () => {
    const t = pressTarget(rect, { x: 5, y: 0.4 }, 2, 1.5);
    expect(t).toEqual({ kind: 'edge', index: 0, at: { x: 5, y: 0 } });
  });

  it('a press far from the ring is nothing (so the view pans)', () => {
    expect(pressTarget(rect, { x: 5, y: 5 }, 2, 1.5)).toBeNull();
    expect(pressTarget([], { x: 0, y: 0 }, 2, 1.5)).toBeNull();
  });

  it('a ring at the minimum size still takes an edge insert', () => {
    const tri: Point[] = [
      { x: 0, y: 0 },
      { x: 10, y: 0 },
      { x: 5, y: 10 },
    ];
    expect(tri.length).toBe(3);
    const t = pressTarget(tri, { x: 5, y: 0.2 }, 1, 1);
    expect(t).toEqual({ kind: 'edge', index: 0, at: { x: 5, y: 0 } });
  });
});

describe('pressTarget with midpoint dots', () => {
  it('a press on an edge midpoint dot inserts exactly at the midpoint', () => {
    const t = pressTarget(rect, { x: 5, y: 0.3 }, 2, 1.5, 5);
    expect(t).toEqual({ kind: 'midpoint', index: 0, at: { x: 5, y: 0 } });
  });

  it('a midpoint dot beats a vertex only when it is the nearer target', () => {
    // a short two-unit edge: its midpoint is one unit from either vertex
    const short: Point[] = [
      { x: 0, y: 0 },
      { x: 2, y: 0 },
      { x: 2, y: 10 },
      { x: 0, y: 10 },
    ];
    expect(pressTarget(short, { x: 1, y: 0 }, 16, 10, 5)?.kind).toBe('midpoint');
    expect(pressTarget(short, { x: 0, y: 0 }, 16, 10, 5)).toEqual({ kind: 'vertex', index: 0 });
  });

  it('with no dot reach the vertex keeps its priority', () => {
    const short: Point[] = [
      { x: 0, y: 0 },
      { x: 2, y: 0 },
      { x: 2, y: 10 },
      { x: 0, y: 10 },
    ];
    expect(pressTarget(short, { x: 1, y: 0 }, 16, 10)?.kind).toBe('vertex');
  });
});

describe('midpoints', () => {
  it('gives one midpoint per edge, closing the ring', () => {
    const m = midpoints(rect);
    expect(m).toEqual([
      { x: 5, y: 0 },
      { x: 10, y: 5 },
      { x: 5, y: 10 },
      { x: 0, y: 5 },
    ]);
  });

  it('stays a suggestion of the unchanged ring: same count, no mutation', () => {
    const before = JSON.stringify(rect);
    const m = midpoints(rect);
    expect(m).toHaveLength(rect.length);
    expect(JSON.stringify(rect)).toBe(before);
    expect(midpoints([])).toEqual([]);
  });
});

describe('editCursor', () => {
  it('a vertex is the grabbing hand, a midpoint or an edge is the add cursor', () => {
    expect(editCursor({ kind: 'vertex', index: 0 }, 'edit', false)).toBe('grab');
    expect(editCursor({ kind: 'midpoint', index: 0, at: { x: 0, y: 0 } }, 'edit', false)).toBe('copy');
    expect(editCursor({ kind: 'edge', index: 0, at: { x: 0, y: 0 } }, 'edit', false)).toBe('copy');
  });

  it('away from the ring the pointer is the plain arrow, and a drag in progress is grabbing', () => {
    expect(editCursor(null, 'edit', false)).toBe('default');
    expect(editCursor({ kind: 'vertex', index: 0 }, 'edit', true)).toBe('grabbing');
    expect(editCursor({ kind: 'midpoint', index: 0, at: { x: 0, y: 0 } }, 'edit', true)).toBe('grabbing');
    expect(editCursor(null, 'edit', true)).toBe('grabbing');
  });

  it('Remove mode only acts on a vertex', () => {
    expect(editCursor({ kind: 'vertex', index: 0 }, 'remove', false)).toBe('pointer');
    expect(editCursor({ kind: 'edge', index: 0, at: { x: 0, y: 0 } }, 'remove', false)).toBe('default');
  });

  it('an unreachable vertex target is not turned into a move cursor in Remove', () => {
    expect(editCursor({ kind: 'midpoint', index: 0, at: { x: 0, y: 0 } }, 'remove', false)).toBe('default');
  });
});

describe('a picked group of points', () => {
  const square = [{ x: 0, y: 0 }, { x: 10, y: 0 }, { x: 10, y: 10 }, { x: 0, y: 10 }];
  const picked = new Set([0, 1]);

  it('boxes the picked points and tells what lies inside', () => {
    const box = pickedBox(square, picked, 0, 2)!;
    expect(box.centre).toEqual({ x: 5, y: 0 });
    expect(box.handle).toEqual({ x: 5, y: -2 });
    expect(box.holds({ x: 5, y: 0 })).toBe(true);
    expect(box.holds({ x: 5, y: 5 })).toBe(false);
    expect(pickedBox(square, new Set(), 0, 2)).toBeNull();
  });

  it('turns and moves them about a centre, leaving the rest', () => {
    const next = transformPicked(square, picked, { x: 5, y: 0 }, { deg: 90, dx: 1 });
    expect(next[0].x).toBeCloseTo(6);
    expect(next[0].y).toBeCloseTo(-5);
    expect(next[2]).toBe(square[2]);
  });
});

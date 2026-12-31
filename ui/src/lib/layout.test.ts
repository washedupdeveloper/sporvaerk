import { describe, expect, it } from 'vitest';

const interior = { minX: 5.25, minY: 5.25, maxX: 78.75, maxY: 36.75 };

const box = (x0: number, y0: number, x1: number, y1: number) => [
  { x: x0, y: y0 },
  { x: x1, y: y0 },
  { x: x1, y: y1 },
  { x: x0, y: y1 },
];

describe('parseInterior', () => {
  it('reads the four numbers of the x-sporvaerk-interior-mm header', () => {
    expect(parseInterior('5.2500:5.2500:78.7500:36.7500')).toEqual(interior);
  });

  it('is null for a missing, short or inverted rect', () => {
    expect(parseInterior(null)).toBeNull();
    expect(parseInterior('')).toBeNull();
    expect(parseInterior('1:2:3')).toBeNull();
    expect(parseInterior('9:5:8:6')).toBeNull();
  });
});

describe('clipToInterior', () => {
  it('leaves a ring already inside the interior untouched', () => {
    const r = box(20, 10, 40, 30);
    expect(clipToInterior(r, interior)).toEqual(r);
  });

  it('clips the 76 x 30 fixture the geometry test pins to 73.5 x 30 = 2205 mm2', () => {
    // the same fixture as the geom test: a 76 x 30 pocket centred in a 2 x 1 bin at margin 5
    const c = clipToInterior(box(4, 6, 80, 36), interior);
    expect(polygonArea(c)).toBeCloseTo(2205, 6);
    expect(Math.min(...c.map((p) => p.x))).toBeCloseTo(5.25, 9);
    expect(Math.max(...c.map((p) => p.x))).toBeCloseTo(78.75, 9);
    expect(Math.min(...c.map((p) => p.y))).toBeCloseTo(6, 9);
    expect(Math.max(...c.map((p) => p.y))).toBeCloseTo(36, 9);
  });

  it('clips a ring crossing the right and bottom edges', () => {
    const c = clipToInterior(box(70, 30, 90, 50), interior);
    expect(polygonArea(c)).toBeCloseTo((78.75 - 70) * (36.75 - 30), 6);
  });

  it('is empty for a ring wholly outside the interior', () => {
    expect(clipToInterior(box(80, 40, 90, 50), interior)).toEqual([]);
  });

  it('clips a ring larger than the interior to the interior itself', () => {
    const c = clipToInterior(box(-10, -10, 100, 100), interior);
    expect(polygonArea(c)).toBeCloseTo((78.75 - 5.25) * (36.75 - 5.25), 6);
    for (const p of c) {
      expect(p.x).toBeGreaterThanOrEqual(5.25 - 1e-9);
      expect(p.x).toBeLessThanOrEqual(78.75 + 1e-9);
      expect(p.y).toBeGreaterThanOrEqual(5.25 - 1e-9);
      expect(p.y).toBeLessThanOrEqual(36.75 + 1e-9);
    }
  });

  it('keeps a concave ring concave: the notch is not filled', () => {
    // an L: 0..40 x 6..10 plus 0..10 x 10..30 (360 mm2); the strip left of 5.25 is 126 mm2
    const l = [
      { x: 0, y: 6 },
      { x: 40, y: 6 },
      { x: 40, y: 10 },
      { x: 10, y: 10 },
      { x: 10, y: 30 },
      { x: 0, y: 30 },
    ];
    const c = clipToInterior(l, interior);
    expect(polygonArea(c)).toBeCloseTo(360 - 126, 6);
    for (const p of c) expect(p.x).toBeGreaterThanOrEqual(5.25 - 1e-9);
  });

  it('never returns a point outside the interior for a many-pointed ring', () => {
    const star: Array<{ x: number; y: number }> = [];
    for (let i = 0; i < 60; i++) {
      const a = (i / 60) * Math.PI * 2;
      const r = i % 2 === 0 ? 45 : 18;
      star.push({ x: 42 + Math.cos(a) * r, y: 21 + Math.sin(a) * r });
    }
    const c = clipToInterior(star, interior);
    expect(c.length).toBeGreaterThan(3);
    for (const p of c) {
      expect(p.x).toBeGreaterThanOrEqual(5.25 - 1e-9);
      expect(p.x).toBeLessThanOrEqual(78.75 + 1e-9);
      expect(p.y).toBeGreaterThanOrEqual(5.25 - 1e-9);
      expect(p.y).toBeLessThanOrEqual(36.75 + 1e-9);
    }
    expect(polygonArea(c)).toBeLessThan(polygonArea(star));
  });
});
import {
  GRID_PITCH_MM,
  clampPlacement,
  clampChannelCentre,
  dragPlacement,
  gridCentre,
  gridMm,
  halfExtent,
  normaliseDegrees,
  clipToInterior,
  outlineCentre,
  parseGrid,
  parseInterior,
  polygonArea,
  alignLines,
  alignSnap,
  placedPoint,
  placedPoints,
  planeCursor,
  planeAnchor,
  panPlane,
  pointInRing,
  snapAngleTo,
  ringAt,
  ringsOverlap,
  translateRing,
  planeViewBox,
  snapTurn,
  turnPlacement,
  channelHalfExtent,
  type Placement,
} from './layout';
import { fingerHoleAt } from './layoutState';
import { IDENTITY, panBy, zoomAbout } from './zoom';

const rect = (w: number, h: number) => [
  { x: -w / 2, y: -h / 2 },
  { x: w / 2, y: -h / 2 },
  { x: w / 2, y: h / 2 },
  { x: -w / 2, y: h / 2 },
];

describe('parseGrid', () => {
  it('reads the API header as two numbers', () => {
    expect(parseGrid('3x4')).toEqual({ x: 3, y: 4 });
    expect(parseGrid(' 2x1 ')).toEqual({ x: 2, y: 1 });
  });

  it('refuses what is not a grid', () => {
    expect(parseGrid(null)).toBeNull();
    expect(parseGrid('')).toBeNull();
    expect(parseGrid('abc')).toBeNull();
    expect(parseGrid('0x3')).toBeNull();
  });

  it('refuses a fractional grid', () => {
    expect(parseGrid('2.5x1')).toBeNull();
  });
});

describe('gridMm and gridCentre', () => {
  it('sizes the plane from the grid and the pitch', () => {
    expect(GRID_PITCH_MM).toBe(42);
    expect(gridMm({ x: 3, y: 4 })).toEqual({ width: 126, height: 168 });
    expect(gridCentre({ x: 3, y: 4 })).toEqual({ x: 63, y: 84 });
  });
});

describe('placedPoints', () => {
  const p: Placement = { tool_id: 1, x_mm: 63, y_mm: 84, rotation_deg: 0 };

  it('places an outline centred on the placement', () => {
    const pts = placedPoints(rect(40, 20), p);
    const c = outlineCentre(pts);
    expect(c.x).toBeCloseTo(63, 6);
    expect(c.y).toBeCloseTo(84, 6);
    expect(Math.max(...pts.map((q) => q.x)) - Math.min(...pts.map((q) => q.x))).toBeCloseTo(40, 6);
    expect(Math.max(...pts.map((q) => q.y)) - Math.min(...pts.map((q) => q.y))).toBeCloseTo(20, 6);
  });

  it('a quarter turn swaps the drawn extents and keeps the centre', () => {
    const pts = placedPoints(rect(40, 20), { ...p, rotation_deg: 90 });
    const c = outlineCentre(pts);
    expect(c.x).toBeCloseTo(63, 6);
    expect(c.y).toBeCloseTo(84, 6);
    expect(Math.max(...pts.map((q) => q.x)) - Math.min(...pts.map((q) => q.x))).toBeCloseTo(20, 6);
    expect(Math.max(...pts.map((q) => q.y)) - Math.min(...pts.map((q) => q.y))).toBeCloseTo(40, 6);
  });
});

describe('ringAt', () => {
  const from: Placement = { tool_id: 1, x_mm: 42, y_mm: 105, rotation_deg: 0 };
  // the ring the API cut for `from`: 50 x 30 centred on the placement
  const ring = box(17, 90, 67, 120);

  it('is the ring itself when the placement has not moved', () => {
    expect(ringAt(ring, from, from)).toBe(ring);
  });

  it('shifts the ring with a drag preview', () => {
    const moved = ringAt(ring, from, { ...from, x_mm: 47, y_mm: 100 });
    const c = outlineCentre(moved);
    expect(c.x).toBeCloseTo(47, 6);
    expect(c.y).toBeCloseTo(100, 6);
    expect(Math.max(...moved.map((q) => q.x)) - Math.min(...moved.map((q) => q.x))).toBeCloseTo(50, 6);
  });

  it('turns the ring a quarter about its own centre, keeping the centre', () => {
    const turned = ringAt(ring, from, { ...from, rotation_deg: 90 });
    const c = outlineCentre(turned);
    expect(c.x).toBeCloseTo(42, 6);
    expect(c.y).toBeCloseTo(105, 6);
    expect(Math.max(...turned.map((q) => q.x)) - Math.min(...turned.map((q) => q.x))).toBeCloseTo(30, 6);
    expect(Math.max(...turned.map((q) => q.y)) - Math.min(...turned.map((q) => q.y))).toBeCloseTo(50, 6);
  });
});

describe('ringsOverlap', () => {
  it('is false for rings that are apart', () => {
    expect(ringsOverlap(box(0, 0, 10, 10), box(20, 0, 30, 10))).toBe(false);
  });

  it('is true when one ring crosses the other', () => {
    expect(ringsOverlap(box(0, 0, 10, 10), box(5, 5, 15, 15))).toBe(true);
  });

  it('is true when one ring is inside the other', () => {
    expect(ringsOverlap(box(2, 2, 4, 4), box(0, 0, 10, 10))).toBe(true);
  });

  it('counts touching as overlapping', () => {
    expect(ringsOverlap(box(0, 0, 10, 10), box(10, 0, 20, 10))).toBe(true);
  });

  it('sees a gap of 5 mm between two 42 x 22 pockets', () => {
    const a = box(0, 0, 42, 22);
    const b = box(0, 27, 42, 49);
    expect(ringsOverlap(a, b)).toBe(false);
    expect(ringsOverlap(a, translateRing(b, 0, -5))).toBe(true);
  });
});

describe('alignLines and alignSnap', () => {
  it('offers the centre, the edges and any handles', () => {
    const ls = alignLines(box(0, 0, 40, 20), [{ x: 5, y: 3 }]);
    expect(ls.filter((l) => l.axis === 'x').map((l) => l.v)).toEqual([0, 20, 40, 5]);
    expect(ls.filter((l) => l.axis === 'y').map((l) => l.v)).toEqual([0, 10, 20, 3]);
  });

  it('snaps to the nearest line within the window and guides it', () => {
    const mine = [
      { axis: 'y' as const, v: 97 },
      { axis: 'x' as const, v: 12 },
    ];
    const targets = [
      { axis: 'y' as const, v: 100 },
      { axis: 'x' as const, v: 40 },
    ];
    const s = alignSnap(mine, targets, 3);
    expect(s.dy).toBe(3);
    expect(s.dx).toBe(0);
    expect(s.guides).toEqual([{ axis: 'y', v: 100 }]);
  });

  it('does not snap beyond the window', () => {
    const s = alignSnap([{ axis: 'x' as const, v: 0 }], [{ axis: 'x' as const, v: 10 }], 3);
    expect(s.dx).toBe(0);
    expect(s.guides).toEqual([]);
  });
});

describe('snapAngleTo', () => {
  it('snaps to a notable angle or a quarter turn within tolerance', () => {
    expect(snapAngleTo(88, [])).toBe(90);
    expect(snapAngleTo(43, [45])).toBe(45);
    expect(snapAngleTo(60, [])).toBe(60);
  });
});

describe('placedPoint', () => {
  it('maps a tool point into the layout frame and turns it with the placement', () => {
    const outline = box(0, 0, 10, 10);
    const p: Placement = { tool_id: 1, x_mm: 50, y_mm: 60, rotation_deg: 0 };
    expect(placedPoint({ x: 2, y: 3 }, outline, p)).toEqual({ x: 47, y: 58 });
    const r = placedPoint({ x: 7, y: 5 }, outline, { ...p, rotation_deg: 90 });
    expect(r.x).toBeCloseTo(50, 6);
    expect(r.y).toBeCloseTo(62, 6);
  });
});

describe('pointInRing', () => {
  it('is inside for a point in a box and outside for one beyond it', () => {
    expect(pointInRing({ x: 5, y: 5 }, box(0, 0, 10, 10))).toBe(true);
    expect(pointInRing({ x: 15, y: 5 }, box(0, 0, 10, 10))).toBe(false);
  });
});

describe('translateRing', () => {
  it('shifts every point, and returns the same ring for no move', () => {
    const r = box(0, 0, 10, 10);
    expect(translateRing(r, 0, 0)).toBe(r);
    expect(translateRing(r, 5, -2)[2]).toEqual({ x: 15, y: 8 });
  });
});

describe('turns and drags', () => {
  const p: Placement = { tool_id: 1, x_mm: 42, y_mm: 21, rotation_deg: 0 };

  it('a turn adds a quarter and wraps at 360', () => {
    expect(turnPlacement(p).rotation_deg).toBe(90);
    expect(turnPlacement({ ...p, rotation_deg: 270 }).rotation_deg).toBe(0);
    expect(normaliseDegrees(-90)).toBe(270);
  });

  it('a drag moves the centre and clamps the outline on the board', () => {
    const g = { x: 2, y: 1 };
    // no outline: the centre itself stays inside the grid
    expect(dragPlacement(p, 10, 0, g)).toMatchObject({ x_mm: 52, y_mm: 21 });
    expect(dragPlacement(p, -100, 0, g).x_mm).toBe(0);
    expect(dragPlacement(p, 0, 100, g).y_mm).toBe(42);
    // a 40 x 20 outline at 0 deg: its half extents keep the whole outline inside
    const o = rect(40, 20);
    expect(dragPlacement(p, 10, 0, g, o)).toMatchObject({ x_mm: 52, y_mm: 21 });
    expect(dragPlacement(p, 100, 0, g, o).x_mm).toBe(84 - 20);
    expect(dragPlacement(p, 0, -50, g, o).y_mm).toBe(10);
  });

  it('a drag rounds to 0.01 mm so the posted payload is stable', () => {
    expect(dragPlacement(p, 0.123456, 0, { x: 2, y: 1 }).x_mm).toBe(42.12);
  });

  it('a turn keeps the turned outline on the board', () => {
    const g = { x: 2, y: 1 };
    const o = rect(40, 20);
    // placed at the far right; after a turn the outline is 20 wide x 40 tall — still fits
    const at = clampPlacement({ ...p, x_mm: 60, y_mm: 21 }, g, o);
    const turned = turnPlacement(at, 90, g, o);
    expect(turned.rotation_deg).toBe(90);
    expect(turned.x_mm).toBeLessThanOrEqual(84 - 10);
    // a 40 x 20 outline turned 90 is 40 tall, taller than a 42 mm row: it stays centred
    expect(turned.y_mm).toBe(21);
  });

  it('placedPoints centres the turned outline on the placement', () => {
    // an L shape: at 30 degrees the turned bounding box is centred on neither of the original
    // corners, and the drawn outline still has to sit on the placement's centre
    const L = [
      { x: 0, y: 0 },
      { x: 40, y: 0 },
      { x: 40, y: 10 },
      { x: 10, y: 10 },
      { x: 10, y: 30 },
      { x: 0, y: 30 },
    ];
    const pts = placedPoints(L, { tool_id: 1, x_mm: 50, y_mm: 60, rotation_deg: 30 });
    const c = outlineCentre(pts);
    expect(c.x).toBeCloseTo(50, 6);
    expect(c.y).toBeCloseTo(60, 6);
  });

  it('halfExtent swaps the extents for a quarter turn', () => {
    expect(halfExtent(rect(40, 20), 0)).toEqual({ x: 20, y: 10 });
    expect(halfExtent(rect(40, 20), 90)).toEqual({ x: 10, y: 20 });
    expect(halfExtent(rect(40, 20), 270)).toEqual({ x: 10, y: 20 });
    expect(halfExtent([], 0)).toEqual({ x: 0, y: 0 });
  });

  it('halfExtent turns with a free angle', () => {
    // a 40 x 20 bar at 45 degrees: (20 + 10) / sqrt(2) = 21.21 on both axes
    const h = halfExtent(rect(40, 20), 45);
    expect(h.x).toBeCloseTo(21.21, 2);
    expect(h.y).toBeCloseTo(21.21, 2);
    // at 30 degrees: 20 cos 30 + 10 sin 30 = 22.32 wide, 20 sin 30 + 10 cos 30 = 18.66 tall
    const t = halfExtent(rect(40, 20), 30);
    expect(t.x).toBeCloseTo(22.32, 2);
    expect(t.y).toBeCloseTo(18.66, 2);
  });
});

describe('plane zoom and pan', () => {
  const box = { x: -8, y: -8, w: 100, h: 226 };

  it('keeps the point under the cursor still when already zoomed', () => {
    const from = { scale: 3, tx: -40, ty: -90 };
    const p = { x: 30, y: 40 };
    const a = planeAnchor(from, box, p);
    const after = zoomAbout(from, 2, a.x, a.y, box.w, box.h, false);
    expect(planeAnchor(after, box, p)).toEqual(a);
  });

  it('pans one screen pixel per pointer pixel, past the edges too', () => {
    // 2 px per unzoomed mm at scale 4 is 8 px per mm on screen
    const v = panPlane({ scale: 4, tx: 0, ty: 0 }, 80, 80, 8);
    const [x, y] = planeViewBox(v, box).split(' ').map(Number);
    expect([x, y]).toEqual([box.x - 10, box.y - 10]);
  });
});

describe('planeViewBox', () => {
  const box = { x: -8, y: -8, w: 100, h: 226 };

  it('is the base box at fit', () => {
    expect(planeViewBox(IDENTITY, box)).toBe('-8 -8 100 226');
  });

  it('zooms about a point and keeps it at the same place in the view', () => {
    // 2x about the millimetre point (42, 105): wrap point (50, 113)
    const v = zoomAbout(IDENTITY, 2, 42 - box.x, 105 - box.y, box.w, box.h);
    const [x, y, w, h] = planeViewBox(v, box).split(' ').map(Number);
    expect(w).toBe(50);
    expect(h).toBe(113);
    expect((42 - x) / w).toBeCloseTo((42 - box.x) / box.w, 6);
    expect((105 - y) / h).toBeCloseTo((105 - box.y) / box.h, 6);
  });

  it('clamps the pan to the base box', () => {
    const v = panBy({ scale: 2, tx: 0, ty: 0 }, 1000, 1000, box.w, box.h);
    const [x, y] = planeViewBox(v, box).split(' ').map(Number);
    // dragged as far as it goes: three quarters of the view lies beyond the base box's edge
    expect(x).toBeCloseTo(box.x - box.w * 0.375, 6);
    expect(y).toBeCloseTo(box.y - box.h * 0.375, 6);
  });
});

describe('snapTurn', () => {
  it('snaps a turn to the nearest quarter turn inside the 2-degree window', () => {
    expect(snapTurn(88)).toBe(90);
    expect(snapTurn(89)).toBe(90);
    expect(snapTurn(82)).toBe(82);
    expect(snapTurn(3)).toBe(3);
    expect(snapTurn(1.7)).toBe(0);
    expect(snapTurn(358)).toBe(0);
    expect(snapTurn(182)).toBe(180);
    expect(snapTurn(271.7)).toBe(270);
  });

  it('keeps an angle outside the window and normalises it', () => {
    expect(snapTurn(4)).toBe(4);
    expect(snapTurn(11.3)).toBe(11.3);
    expect(snapTurn(45)).toBe(45);
    expect(snapTurn(-90)).toBe(270);
    expect(snapTurn(-8)).toBe(352);
  });

  it('takes its own window', () => {
    expect(snapTurn(80, 0)).toBe(80);
    expect(snapTurn(80, 12)).toBe(90);
  });
});

describe('planeCursor', () => {
  it('names the gesture a press over each element would do', () => {
    expect(planeCursor('pocket', false, false)).toBe('grab');
    expect(planeCursor('rotate', false, false)).toBe('pointer');
    expect(planeCursor('remove', false, false)).toBe('pointer');
    expect(planeCursor('reset', false, false)).toBe('pointer');
    expect(planeCursor(null, false, false)).toBe('default');
  });

  it('closes the hand while dragging, wherever the pointer is', () => {
    expect(planeCursor('pocket', true, false)).toBe('grabbing');
    expect(planeCursor('rotate', true, false)).toBe('grabbing');
    expect(planeCursor(null, true, false)).toBe('grabbing');
  });

  it('promises nothing while the bin generates', () => {
    expect(planeCursor('pocket', false, true)).toBe('default');
    expect(planeCursor('rotate', false, true)).toBe('default');
    expect(planeCursor(null, false, true)).toBe('default');
  });

  it('a drag wins over busy', () => {
    expect(planeCursor('pocket', true, true)).toBe('grabbing');
  });
});

describe('channelHalfExtent', () => {
  const cut = (over: Partial<import('./api').Cut> = {}): import('./api').Cut => ({
    x: 42, y: 42, radius: 6, shape: 'stadium', width: 40, height: 12, rotation: 0,
    corner_radius: null, depth_override: null, ...over,
  });

  it('is the radius for a round shape', () => {
    expect(channelHalfExtent(cut({ shape: 'circle', radius: 5 }))).toEqual({ x: 5, y: 5 });
    const turned = channelHalfExtent(cut({ shape: 'square', radius: 5, width: 40, rotation: 45 }));
    expect(turned.x).toBeCloseTo(7.07, 2);
  });

  it('is half the sides for a stadium at rotation 0', () => {
    expect(channelHalfExtent(cut({ width: 40, height: 12 }))).toEqual({ x: 20, y: 6 });
  });

  it('swaps the sides at rotation 90', () => {
    expect(channelHalfExtent(cut({ width: 40, height: 12, rotation: 90 }))).toEqual({ x: 6, y: 20 });
  });
});

describe('clampChannelCentre', () => {
  const grid = { x: 2, y: 2 }; // 84x84 mm; inset 2.6; stadium 40x12 -> half 20x6
  const at = (x: number, y: number, over: Partial<import('./api').Cut> = {}) => ({
    ...fingerHoleAt({ x, y }, 'stadium'),
    ...over,
  });

  it('leaves a centre inside the keep-out untouched', () => {
    const c = at(42, 42);
    expect({ x: clampChannelCentre(c, grid, 2.6).x, y: clampChannelCentre(c, grid, 2.6).y }).toEqual({
      x: 42,
      y: 42,
    });
  });

  it('pulls a centre dragged into the wall back to the keep-out', () => {
    // lo = inset + half = 2.6 + 20 = 22.6 (x), 2.6 + 6 = 8.6 (y)
    const c = clampChannelCentre(at(1, 1), grid, 2.6);
    expect(c.x).toBe(22.6);
    expect(c.y).toBe(8.6);
    // the far wall: hi = 84 - 2.6 - half
    expect(clampChannelCentre(at(200, 200), grid, 2.6).x).toBe(61.4);
    expect(clampChannelCentre(at(200, 200), grid, 2.6).y).toBe(75.4);
  });

  it('centres a channel larger than the keep-out', () => {
    const c = clampChannelCentre(at(5, 42, { width: 100, height: 12 }), grid, 2.6);
    expect(c.x).toBe(42);
  });
});

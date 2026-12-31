import { describe, expect, it } from 'vitest';
import { clipToInterior, polygonArea } from './layout';
import {
  cutCornerRadius,
  cutFootprint,
  cutHeight,
  cutWidth,
  shapeLabel,
  sizedByRadius,
} from './holeShape';

const ringArea = (pts: Array<{ x: number; y: number }>) => polygonArea(pts);
const bbox = (pts: Array<{ x: number; y: number }>) => ({
  w: Math.max(...pts.map((p) => p.x)) - Math.min(...pts.map((p) => p.x)),
  h: Math.max(...pts.map((p) => p.y)) - Math.min(...pts.map((p) => p.y)),
});

describe('cutFootprint', () => {
  const at = (shape: 'square' | 'circle' | 'cylinder' | 'rectangle' | 'stadium' | 'rounded_square', extra: object) => ({
    x: 10,
    y: 20,
    radius: 5,
    shape,
    rotation: 0,
    width: null,
    height: null,
    corner_radius: null,
    depth_override: null,
    ...extra,
  });

  it('is the sharp rectangle of a square: 2r x 2r, corner radius 0', () => {
    const cut = at('square', {});
    expect(cutCornerRadius(cut)).toBe(0);
    const pts = cutFootprint(cut);
    expect(pts.length).toBe(4);
    expect(bbox(pts)).toEqual({ w: 10, h: 10 });
    expect(ringArea(pts)).toBeCloseTo(100, 9);
    // centred on the cut's centre
    expect(Math.min(...pts.map((p) => p.x))).toBeCloseTo(5, 9);
    expect(Math.min(...pts.map((p) => p.y))).toBeCloseTo(15, 9);
  });

  it('is a rounded rectangle for a stadium: half the short side', () => {
    const cut = at('stadium', { width: 40, height: 12 });
    expect(cutCornerRadius(cut)).toBe(6);
    const pts = cutFootprint(cut);
    expect(bbox(pts).w).toBeCloseTo(40, 9);
    expect(bbox(pts).h).toBeCloseTo(12, 9);
    // a stadium's area is w*h - (4 - pi) * r^2
    expect(ringArea(pts)).toBeCloseTo(40 * 12 - (4 - Math.PI) * 36, 0);
  });

  it('takes 20 % of the short side for a rounded square, clamped to half', () => {
    expect(cutCornerRadius(at('rounded_square', { width: 20, height: 20 }))).toBe(4);
    expect(cutCornerRadius(at('rounded_square', { width: 20, height: 20, corner_radius: 50 }))).toBe(10);
  });

  it('samples a circle at its radius', () => {
    const pts = cutFootprint(at('circle', {}));
    expect(pts.length).toBeGreaterThan(16);
    for (const p of pts) {
      expect(Math.hypot(p.x - 10, p.y - 20)).toBeCloseTo(5, 9);
    }
    expect(ringArea(pts)).toBeCloseTo(Math.PI * 25, 0);
  });

  it('turns the footprint by the cut rotation', () => {
    const flat = cutFootprint(at('rectangle', { width: 40, height: 12 }));
    const turned = cutFootprint(at('rectangle', { width: 40, height: 12, rotation: 90 }));
    expect(bbox(flat)).toEqual({ w: 40, h: 12 });
    expect(bbox(turned).w).toBeCloseTo(12, 9);
    expect(bbox(turned).h).toBeCloseTo(40, 9);
  });

  it('clipped to the interior keeps only the part the geometry cuts', () => {
    // a 40 x 12 stadium centred at (10, 20) crosses the left edge of the interior (5.25)
    const pts = cutFootprint(at('stadium', { width: 40, height: 12 }));
    const clipped = clipToInterior(pts, { minX: 5.25, minY: 5.25, maxX: 78.75, maxY: 36.75 });
    expect(polygonArea(clipped)).toBeLessThan(polygonArea(pts));
    for (const p of clipped) expect(p.x).toBeGreaterThanOrEqual(5.25 - 1e-9);
  });
});

describe('sizedByRadius', () => {
  it('is true for a drill, a dish and a square', () => {
    expect(sizedByRadius('circle')).toBe(true);
    expect(sizedByRadius('cylinder')).toBe(true);
    expect(sizedByRadius('square')).toBe(true);
  });

  it('is false for a stadium or rectangle, which are sized by width and height', () => {
    expect(sizedByRadius('stadium')).toBe(false);
    expect(sizedByRadius('rectangle')).toBe(false);
    expect(sizedByRadius('rounded_square')).toBe(false);
  });
});

describe('cutWidth/cutHeight', () => {
  it('prefers the explicit side and falls back to twice the radius', () => {
    const cut = { x: 0, y: 0, radius: 5, shape: 'stadium' as const, width: 44, height: 26, rotation: 0 };
    expect(cutWidth(cut)).toBe(44);
    expect(cutHeight(cut)).toBe(26);
  });

  it('falls back when a side is absent', () => {
    const cut = { x: 0, y: 0, radius: 6, shape: 'square' as const, rotation: 0 };
    expect(cutWidth(cut)).toBe(12);
    expect(cutHeight(cut)).toBe(12);
  });
});

describe('shapeLabel', () => {
  it('reads a shape name plainly', () => {
    expect(shapeLabel('rounded_square')).toBe('rounded square');
    expect(shapeLabel('stadium')).toBe('Channel');
  });
});

import { HOLE_SHAPES, cutWithShape } from './holeShape';

const cut = (over: Partial<import('./api').Cut> = {}): import('./api').Cut => ({
  x: 0,
  y: -13,
  radius: 6,
  shape: 'stadium',
  width: 44,
  height: 26,
  rotation: 0,
  corner_radius: null,
  depth_override: null,
  ...over,
});

describe('HOLE_SHAPES', () => {
  it('lists the seven cut shapes', () => {
    expect(HOLE_SHAPES).toEqual([
      'circle',
      'cylinder',
      'square',
      'rectangle',
      'stadium',
      'rounded_square',
      'filleted_rectangle',
    ]);
  });
});

describe('cutWithShape', () => {
  it('switching a stadium to a circle keeps the radius and clears the sides', () => {
    const next = cutWithShape(cut({ shape: 'stadium', width: 44, height: 26, radius: 6 }), 'circle');
    expect(next.shape).toBe('circle');
    expect(next.radius).toBe(6);
    expect(next.width).toBeNull();
    expect(next.height).toBeNull();
    expect(next.corner_radius).toBe(6);
  });

  it('switching a circle to a stadium sets the sides to twice the radius', () => {
    const next = cutWithShape(cut({ shape: 'circle', radius: 5, width: null, height: null }), 'stadium');
    expect(next.shape).toBe('stadium');
    expect(next.width).toBe(10);
    expect(next.height).toBe(10);
    expect(next.corner_radius).toBe(5);
  });

  it('a square has no corner radius', () => {
    const next = cutWithShape(cut({ shape: 'stadium' }), 'square');
    expect(next.corner_radius).toBe(0);
    expect(next.width).toBeNull();
  });

  it('keeps the depth override', () => {
    const next = cutWithShape(cut({ depth_override: 10 }), 'rectangle');
    expect(next.depth_override).toBe(10);
  });
});

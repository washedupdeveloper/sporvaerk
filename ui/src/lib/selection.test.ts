import { describe, expect, it } from 'vitest';
import type { Cut } from './api';
import { cutInToolFrame, cutOnPlane, placedPoints, placementFrame } from './layout';
import {
  describe as summary,
  holdInside,
  limitScale,
  originalSize,
  removeItems,
  regroup,
  shiftInside,
  toggleKey,
  transformItems,
  withGroups,
  type PlaneItems,
} from './selection';

const hole: Cut = { x: 30, y: 20, radius: 5, shape: 'circle', rotation: 0 };
const items: PlaneItems = {
  placements: [{ tool_id: 1, x_mm: 10, y_mm: 20, rotation_deg: 0 }],
  channels: [hole, { ...hole, pinned_to: 1 }],
  labels: [],
};

describe('grouping', () => {
  const grouped = regroup(items, new Set(['t1', 'c0']), true);

  it('picks the whole group from one member, and drops it again', () => {
    expect([...withGroups(grouped, ['c0'])].sort()).toEqual(['c0', 't1']);
    expect([...toggleKey(grouped, new Set(['t1', 'c0']), 'c0')]).toEqual([]);
  });

  it('ungroups', () => {
    const apart = regroup(grouped, new Set(['t1', 'c0']), false);
    expect([...withGroups(apart, ['c0'])]).toEqual(['c0']);
  });
});

describe('transformItems', () => {
  it('turns and resizes the pick about the centre, taking pinned channels along', () => {
    const out = transformItems(items, new Set(['t1']), { x: 20, y: 20 }, { deg: 180, scale: 2 });
    expect(out.placements[0].x_mm).toBeCloseTo(40, 6);
    expect(out.placements[0].scale).toBe(2);
    expect(out.channels[0]).toBe(items.channels[0]);
    expect(out.channels[1].x).toBeCloseTo(0, 6);
    expect(out.channels[1].radius).toBe(10);
  });
});

describe('a resized placement', () => {
  const outline = [
    { x: 0, y: 0 },
    { x: 10, y: 0 },
    { x: 10, y: 4 },
    { x: 0, y: 4 },
  ];
  const p = { tool_id: 1, x_mm: 50, y_mm: 50, rotation_deg: 0, scale: 2 };

  it('grows about its centre, finger holes with it, and maps a hole back', () => {
    expect(placedPoints(outline, p)[0]).toEqual({ x: 40, y: 46 });
    const frame = placementFrame(outline, p);
    const on = cutOnPlane({ ...hole, x: 5, y: 2 }, frame);
    expect([on.x, on.y, on.radius]).toEqual([50, 50, 10]);
    expect(cutInToolFrame(on, frame).radius).toBe(5);
  });
});

describe('limits', () => {
  const inner = { minX: 0, minY: 0, maxX: 100, maxY: 50 };

  it('brings a box back inside, and says when it cannot fit', () => {
    expect(shiftInside({ minX: -5, minY: 40, maxX: 10, maxY: 60 }, inner)).toEqual({ dx: 5, dy: -10, fits: true });
    expect(shiftInside({ minX: 0, minY: 0, maxX: 10, maxY: 60 }, inner).fits).toBe(false);
  });

  it('holds a resize within what the API takes', () => {
    const big = { ...items, placements: [{ ...items.placements[0], scale: 4 }] };
    expect(limitScale(big, new Set(['t1']), 9)).toBe(2.5);
    expect(limitScale(items, new Set(['t1']), 0.01)).toBe(0.1);
  });
});

describe('a tool in a turned selection', () => {
  it('lands exactly where a rigid turn puts every point, lopsided outline or not', () => {
    const outline = [
      { x: 0, y: 0 },
      { x: 30, y: 0 },
      { x: 0, y: 10 },
    ];
    const lone = { ...items, channels: [] };
    const out = transformItems(lone, new Set(['t1']), { x: 0, y: 0 }, { deg: 45 }, new Map([[1, outline]]));
    const before = placedPoints(outline, lone.placements[0])[1];
    const after = placedPoints(outline, out.placements[0])[1];
    expect(after.x).toBeCloseTo((before.x - before.y) * Math.SQRT1_2, 6);
    expect(after.y).toBeCloseTo((before.x + before.y) * Math.SQRT1_2, 6);
  });
});

describe('menu actions', () => {
  const big = { ...items, placements: [{ ...items.placements[0], scale: 2 }] };

  it('says what is picked, and restores the traced size', () => {
    expect(summary(big, new Set(['t1']))).toEqual({ count: 1, grouped: false, resized: true });
    expect(originalSize(big, new Set(['t1'])).placements[0].scale).toBeUndefined();
  });

  it('removes the pick and frees what was pinned to a removed tool', () => {
    const out = removeItems(items, new Set(['t1', 'c0']));
    expect(out.placements).toEqual([]);
    expect(out.channels).toEqual([{ ...hole, pinned_to: null }]);
  });
});

describe('holdInside', () => {
  const inner = { minX: 5, minY: 5, maxX: 79, maxY: 79 };
  const at = { tool_id: 1, x_mm: 40, y_mm: 40, rotation_deg: 0 };
  /** 20 x 10 about the placement. */
  const band = [
    { x: 30, y: 35 },
    { x: 50, y: 35 },
    { x: 50, y: 45 },
    { x: 30, y: 45 },
  ];

  it('pulls a tool dropped at the wall back until its margin band is inside', () => {
    const out = holdInside({ ...at, x_mm: 76, y_mm: 6 }, band, at, inner);
    expect([out.x_mm, out.y_mm]).toEqual([69, 10]);
  });

  it('measures the band turned with the tool, and leaves a tool that is inside', () => {
    const turned = holdInside({ ...at, y_mm: 8, rotation_deg: 90 }, band, at, inner);
    expect(turned.y_mm).toBeCloseTo(15, 6);
    expect(holdInside(at, band, at, inner)).toEqual(at);
  });
});

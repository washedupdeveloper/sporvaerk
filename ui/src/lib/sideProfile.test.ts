import { describe, expect, it } from 'vitest';
import type { Point } from './api';
import { depthFrom, type ToolShots } from './sideProfile';

/** A wedge 80 mm long, 4 mm thick at one end and 8 mm at the other. */
const side = [
  { x: 0, y: 0 },
  { x: 80, y: 0 },
  { x: 80, y: 8 },
  { x: 0, y: 4 },
];
/** The same tool from above, 100 mm long, lengthways down the page. */
const outline = [
  { x: 0, y: 0 },
  { x: 10, y: 0 },
  { x: 10, y: 100 },
  { x: 0, y: 100 },
];

/** Traced photos by view, holding just the outlines. */
const photos = (rings: Record<string, Point[]>, rest: Partial<ToolShots> = {}): ToolShots => ({
  files: {},
  traces: Object.fromEntries(
    Object.entries(rings).map(([view, points]) => [
      view,
      { id: 1, traced: { outlines: [{ points, width_mm: 1, height_mm: 1, aligned_deg: 0 }] } as never },
    ]),
  ),
  ...rest,
});
/** Its right end at the top, so the wedge's slope is on the face away from the front. */
const read = (rest: Partial<ToolShots> = {}) => depthFrom(photos({ left: side }, rest), outline)!;

describe('depthFrom', () => {
  it('reads each slice of the side outline onto the tool’s own length', () => {
    const p = read();
    expect(p.axisDeg).toBe(90);
    expect([p.sideLength, p.toolLength]).toEqual([80, 100]);
    expect(p.stations).toHaveLength(32);
    expect(p.stations[0]).toEqual({ u: 1.5625, thickness_mm: 4.1 });
    expect(p.stations[31]).toEqual({ u: 98.4375, thickness_mm: 8 });
  });

  it('matches the two from the tops marked on them', () => {
    // the side's top said to be its right end, then the front's said to be its bottom end
    expect(read({ tops: { left: 1 } }).stations[0]).toEqual({ u: 1.5625, thickness_mm: 8 });
    expect(read({ tops: { front: 2 } }).stations[0]).toEqual({ u: 1.5625, thickness_mm: 8 });
    expect(read({ tops: { left: 1, front: 2 } }).stations[0]).toEqual({ u: 1.5625, thickness_mm: 4.1 });
  });

  it('follows the underside of the face marked as not the front', () => {
    // lying left to right the front is the lower edge: the back is the flat top one
    expect(read().under).toEqual(Array(32).fill(0));
    // the other way round the slope is underneath, so the thin end is off the ground
    const under = read({ backwards: { left: true } }).under;
    expect(under[0]).toBeGreaterThan(3.5);
    expect(under[31]).toBeLessThan(0.2);
  });

  it('curves the floor across by an end photo, from the front photo’s left', () => {
    // seen from the top end: front at the bottom, the right corner of the back cut away
    const end = [
      { x: 0, y: 0 },
      { x: 30, y: 0 },
      { x: 40, y: 10 },
      { x: 40, y: 20 },
      { x: 0, y: 20 },
    ];
    const p = depthFrom(photos({ top: end }), outline)!;
    expect(p.stations[0]).toEqual({ u: 1.5625, thickness_mm: 20 });
    // the pocket's strips run from the axis turned a quarter, here the right to the left
    expect(p.cross[0]).toBeGreaterThan(0);
    expect(p.cross.slice(10)).toEqual(Array(22).fill(0));
  });

  it('is nothing without a traced side or end', () => {
    expect(depthFrom(photos({ back: side }), outline)).toBeNull();
  });
});

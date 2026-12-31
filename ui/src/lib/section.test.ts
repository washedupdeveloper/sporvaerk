import { describe, expect, it } from 'vitest';
import { curve, fromPhotos, reread, simplify } from './section';

const box = [{ x: -20, y: -50 }, { x: 20, y: -50 }, { x: 20, y: 50 }, { x: -20, y: 50 }];

describe('cross sections', () => {
  it('runs smoothly between points, straight between sharp ones, and never past them', () => {
    const knots = [{ at: 0, rise: 0 }, { at: 0.5, rise: 10 }, { at: 1, rise: 10 }];
    expect(curve(knots, 0.125)).toBeLessThan(2.5);
    expect(curve(knots, 0.75)).toBe(10);
    expect(curve(knots.map((k) => ({ ...k, sharp: true })), 0.125)).toBe(2.5);
    expect(curve(knots, -1)).toBe(0);
  });

  it('drops points that add nothing', () => {
    const knots = [0, 0.25, 0.5, 0.75, 1].map((at) => ({ at, rise: at > 0.5 ? 4 : 0 }));
    expect(simplify(knots, 0.1).map((k) => k.at)).toEqual([0, 0.5, 0.75, 1]);
  });

  it('starts flat without photos, along the longer side, and keeps a floor when turned', () => {
    const guess = fromPhotos({ files: {} }, box);
    expect(guess).toEqual({ deg: 90, length: [{ at: 0, rise: 0 }, { at: 1, rise: 0 }], width: [0, 0.5, 1].map((at) => ({ at, rise: 0 })) });
    // a floor that rises toward the bottom end reads as rising across once the lines are turned
    const slope = { ...guess, length: [{ at: 0, rise: 0, sharp: true }, { at: 1, rise: 10, sharp: true }] };
    const turned = reread(box, slope, { x: 0, y: 25, deg: 0 });
    expect(Math.max(...turned.length.map((k) => k.rise))).toBeLessThan(0.5);
    expect(turned.width.at(-1)!.rise * 100).toBeCloseTo(10, 0);
  });
});

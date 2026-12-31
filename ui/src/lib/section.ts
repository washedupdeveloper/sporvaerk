// The two cross sections of a tool's pocket floor, one along a line and one across it, as points
// the user can fine-tune. The backend cuts the floor from the same points (pocket.rs).
import type { Point, Tool } from './api';
import { depthFrom, type ToolShots } from './sideProfile';
import { bounds } from './selection';

/** Where along the line (0 to 1), how far the floor rises there, and whether it turns sharply. */
export interface Knot {
  at: number;
  rise: number;
  sharp?: boolean;
}

/** `length` runs along the line at `deg`, its rise in mm; `width` across it, in parts of the
 *  outline's width. The floor under a point is the sum of the two. */
export interface Section {
  deg: number;
  length: Knot[];
  width: Knot[];
}

/** Where the crosshair sits, in the outline's frame, and how it is turned. */
export interface Mark {
  x: number;
  y: number;
  deg: number;
}

const clamp = (v: number) => Math.min(1, Math.max(0, v));
const flat = (...at: number[]): Knot[] => at.map((a) => ({ at: a, rise: 0 }));
const lengthDeg = (outline: Point[]) => {
  const b = bounds(outline);
  return b.maxY - b.minY >= b.maxX - b.minX ? 90 : 0;
};

/** The curve through the points: smooth, never past them, straight into a sharp one, and level
 *  beyond both ends. The same as pocket.rs `curve`. */
export function curve(knots: Knot[], x: number): number {
  const n = knots.length;
  if (!n) return 0;
  let i = 0;
  while (i < n && knots[i].at <= x) i++;
  if (i === 0) return knots[0].rise;
  if (i === n) return knots[n - 1].rise;
  const secant = (k: number) => {
    const wide = knots[k + 1].at - knots[k].at;
    return wide <= 1e-9 ? 0 : (knots[k + 1].rise - knots[k].rise) / wide;
  };
  const slope = (k: number) => {
    if (knots[k].sharp) return secant(i - 1);
    if (k === 0 || k === n - 1 || knots[k + 1].at - knots[k].at <= 1e-9) return 0;
    const [a, b] = [secant(k - 1), secant(k)];
    return a * b <= 0 ? 0 : (2 * a * b) / (a + b);
  };
  const [p, q] = [knots[i - 1], knots[i]];
  const h = q.at - p.at;
  const t = (x - p.at) / h;
  const [t2, t3] = [t * t, t * t * t];
  return (
    p.rise * (2 * t3 - 3 * t2 + 1) +
    slope(i - 1) * h * (t3 - 2 * t2 + t) +
    q.rise * (3 * t2 - 2 * t3) +
    slope(i) * h * (t3 - t2)
  );
}

/** An outline seen along the line at `deg`: `f` of the way along it, `v` mm across it. */
export function frame(outline: Point[], deg: number) {
  const a = (deg * Math.PI) / 180;
  const [c, s] = [Math.cos(a), Math.sin(a)];
  const uv = outline.map((p) => ({ u: p.x * c + p.y * s, v: -p.x * s + p.y * c }));
  const lo = Math.min(...uv.map((p) => p.u));
  const span = Math.max(...uv.map((p) => p.u)) - lo || 1;
  return {
    at: (p: Point) => ({ f: (p.x * c + p.y * s - lo) / span, v: -p.x * s + p.y * c }),
    point: (f: number, v: number): Point => ({ x: (lo + f * span) * c - v * s, y: (lo + f * span) * s + v * c }),
    /** The outline's two edges across, at `f`; the rounded ends are read a little inside. */
    across(f: number): [number, number] {
      const u = lo + Math.min(0.94, Math.max(0.06, f)) * span;
      const hits = uv.flatMap((p, i) => {
        const q = uv[(i + 1) % uv.length];
        return (p.u - u) * (q.u - u) <= 0 && p.u !== q.u ? [p.v + ((q.v - p.v) * (u - p.u)) / (q.u - p.u)] : [];
      });
      return [Math.min(...hits), Math.max(...hits)];
    },
  };
}

/** How far across the width `v` lies at `f`, 0 to 1, and the width there. */
export function placeAcross(of: ReturnType<typeof frame>, f: number, v: number) {
  const [a, b] = of.across(f);
  return { t: clamp((v - a) / (b - a || 1)), width: b - a };
}

/** Fewer points for the same curve: those no more than `tolerance` off the line between their
 *  neighbours are dropped. */
export function simplify(knots: Knot[], tolerance: number): Knot[] {
  if (knots.length <= 2) return knots;
  const [a, b] = [knots[0], knots[knots.length - 1]];
  let [worst, far] = [0, 0];
  knots.forEach((k, i) => {
    const off = Math.abs(k.rise - a.rise - ((b.rise - a.rise) * (k.at - a.at)) / (b.at - a.at || 1));
    if (off > far) [worst, far] = [i, off];
  });
  if (far <= tolerance) return [a, b];
  return [...simplify(knots.slice(0, worst + 1), tolerance), ...simplify(knots.slice(worst), tolerance).slice(1)];
}

/** Points that reach both ends, rounded for the request. */
const ended = (knots: Knot[]) =>
  [{ ...knots[0], at: 0 }, ...knots.slice(1, -1), { ...knots[knots.length - 1], at: 1 }].map((k) => ({
    ...k,
    at: Math.round(k.at * 1000) / 1000,
    rise: Math.round(k.rise * 1000) / 1000,
  }));

/** The same floor as `base`, read along and across the crosshair's lines. */
export function reread(outline: Point[], base: Section, mark: Mark): Section {
  const [was, now] = [frame(outline, base.deg), frame(outline, mark.deg)];
  const rise = (p: Point) => {
    const { f, v } = was.at(p);
    const { t, width } = placeAcross(was, f, v);
    return curve(base.length, f) + curve(base.width, t) * width;
  };
  const here = now.at(mark);
  const [a, b] = now.across(here.f);
  const cross = Array.from({ length: 33 }, (_, i) => rise(now.point(here.f, a + ((b - a) * i) / 32)));
  const low = Math.min(...cross);
  const width = simplify(cross.map((r, i) => ({ at: i / 32, rise: r - low })), 0.4).map((k) => ({ ...k, rise: k.rise / (b - a) }));
  const along = Array.from({ length: 49 }, (_, i) => {
    const f = Math.min(0.94, Math.max(0.06, i / 48));
    const [lo, hi] = now.across(f);
    const v = Math.min(hi, Math.max(lo, here.v));
    return { at: i / 48, rise: rise(now.point(f, v)) - curve(width, placeAcross(now, f, v).t) * (hi - lo) };
  });
  const least = Math.min(...along.map((k) => k.rise));
  const length = simplify(along.map((k) => ({ ...k, rise: k.rise - least })), 0.4);
  const read = { deg: mark.deg, length: ended(length), width: ended(width) };
  return isStraight(base) ? straight(read) : read;
}

/** Whether every point is run into straight, as points taken as traced are. */
export const isStraight = (s: Section) => [...s.length, ...s.width].every((k) => k.sharp);
const straight = (s: Section): Section => ({
  deg: s.deg,
  length: s.length.map((k) => ({ ...k, sharp: true })),
  width: s.width.map((k) => ({ ...k, sharp: true })),
});

/** The most points a section holds, as the backend takes them. */
export const MAX_KNOTS = 256;

/** The points within `tolerance` of the same curve, and no more than the backend takes. With no
 *  tolerance every point is kept that fits. */
function thinned(knots: Knot[], tolerance: number): Knot[] {
  if (!tolerance && knots.length <= MAX_KNOTS) return knots;
  const out = simplify(knots, tolerance);
  return out.length > MAX_KNOTS ? thinned(knots, tolerance * 1.3 || 0.05) : out;
}

/** The best guess from a profile: stations along `deg`, the underside's height at each and the
 *  rise across, read at `crossAt` (else in even strips). `near` is how close in mm to keep. */
function fromProfile(
  outline: Point[],
  deg: number,
  stations: { u: number; thickness_mm: number }[],
  under: number[],
  cross: number[],
  crossAt: number[] = cross.map((_, i) => (i + 0.5) / cross.length),
  near = 0.4,
): Section {
  const a = (deg * Math.PI) / 180;
  const us = outline.map((p) => p.x * Math.cos(a) + p.y * Math.sin(a));
  const [lo, span] = [Math.min(...us), Math.max(...us) - Math.min(...us) || 1];
  const thickest = Math.max(...stations.map((s) => s.thickness_mm));
  const known = under.length === stations.length;
  const rise = stations.map((s, i) => (known ? under[i] : (thickest - s.thickness_mm) / 2));
  const least = Math.min(...rise);
  const length = stations.map((s, i) => ({ at: clamp((s.u - lo) / span), rise: rise[i] - least })).sort((p, q) => p.at - q.at);
  const b = frame(outline, deg).across(0.5);
  const tolerance = near / (b[1] - b[0] || 1);
  return {
    deg,
    length: length.length ? ended(thinned(length, near)) : flat(0, 1),
    width: cross.length ? ended(thinned(cross.map((r, i) => ({ at: crossAt[i], rise: r })), tolerance)) : flat(0, 0.5, 1),
  };
}

/** What the photos give: smoothed, or `exact`, straight through the side and end photos' own
 *  traced points. */
export function fromPhotos(shots: ToolShots, outline: Point[], exact = false): Section {
  const p = depthFrom(shots, outline, exact);
  if (!p) return fromProfile(outline, lengthDeg(outline), [], [], []);
  const guess = fromProfile(outline, p.axisDeg, p.stations, p.under, p.cross, p.crossAt, exact ? 0 : 0.4);
  return exact ? straight(guess) : guess;
}

export function fromTool(tool: Tool): Section {
  const shape = tool.profile_shape;
  const deg = tool.profile_axis_deg ?? lengthDeg(tool.outline);
  if (shape?.length?.length) return { deg, length: shape.length, width: shape.width?.length ? shape.width : flat(0, 0.5, 1) };
  return fromProfile(tool.outline, deg, tool.stations, shape?.under ?? [], shape?.cross ?? []);
}

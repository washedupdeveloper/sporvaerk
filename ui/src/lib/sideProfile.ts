// The pocket floor read from the other photos. A side photo (the tool lying on its side) gives
// its thickness and how its underside runs along the length; an end photo (top or bottom) gives
// how the underside curves across it.

import type { Point, Station, Traced } from './api';
import { largestOutline } from './trace';

/** How many places along the length, and strips across it, the floor is sampled at. */
export const SIDE_STATIONS = 32;

/** Extra photos of the tool being traced, by view, held until the tool is saved. */
/** A side photo's scale, by its paper's corners or by a length measured with a caliper, in the
 *  photo's own pixels. */
export type Sheet = {
  id: number;
  width: number;
  height: number;
  mode: 'sheet' | 'reference';
  paper: string;
  corners: Point[];
  start: Point;
  end: Point;
  mm: string;
  /** Its photo has been on the left pane at least once, which qualifies it to be traced. */
  seen?: boolean;
  /** The upload holds the scale these points give. */
  scaled?: boolean;
};

export type ToolShots = {
  files: Record<string, File>;
  /** The front's points as last sent to scale it, so a trace knows when they have moved. */
  front?: string;
  /** Each uploaded photo and how it is to be scaled. */
  sheets?: Record<string, Sheet>;
  /** Why a photo's upload or trace failed. */
  errors?: Record<string, string>;
  /** Each photo that could be traced: its session, and the outline as it now stands. */
  traces?: Record<string, { id: number; traced: Traced }>;
  /** How a side photo is shown in the pane. */
  turns?: Record<string, Turn>;
  /** The photo edge each view's tool has its top at (an end photo: its front), where said:
   *  0 up, 1 right, 2 bottom, 3 left. */
  tops?: Record<string, number>;
  /** The user's own cross sections of the floor, in place of what the photos give. */
  section?: import('./section').Section;
  /** Side photos whose front face is on the other edge from the usual one. */
  backwards?: Record<string, boolean>;
  /** The step each photo still being read is on, by view; unset when none is. */
  reading?: Record<string, string>;
};

/** A caliper scale needs its length typed; the paper's corners are usable as they are. */
export const hasScale = (s: Sheet) => s.mode === 'sheet' || Number(s.mm) > 0;

/** Where a photo stands: the step it is on or what came of it; `!` until it has been opened. */
export function shotState(s: ToolShots, view: string): string {
  if (!s.files[view]) return '';
  if (s.reading?.[view]) return s.reading[view];
  if (s.errors?.[view]) return 'Failed';
  if (s.traces?.[view]) return 'Done';
  const sheet = s.sheets?.[view];
  if (!sheet) return '';
  if (!sheet.seen) return '!';
  if (sheet.scaled) return 'Scaled';
  return hasScale(sheet) ? 'Ready' : 'Needs length';
}

/** A photo mirrored left to right, then turned in quarter turns clockwise. */
export type Turn = { quarter: number; mirror: boolean };
export const NO_TURN: Turn = { quarter: 0, mirror: false };

/** A direction on the photo as it shows on screen, and back. */
export function turnVector({ x, y }: Point, t: Turn): Point {
  let [u, v] = [t.mirror ? -x : x, y];
  for (let i = 0; i < t.quarter; i++) [u, v] = [-v, u];
  return { x: u, y: v };
}
export function unturnVector({ x, y }: Point, t: Turn): Point {
  let [u, v] = [x, y];
  for (let i = 0; i < t.quarter; i++) [u, v] = [v, -u];
  return { x: t.mirror ? -u : u, y: v };
}

/** The next turn for each button, as seen on screen. */
export const rotated = (t: Turn): Turn => ({ ...t, quarter: (t.quarter + 1) % 4 });
export const flippedAcross = (t: Turn): Turn => ({ quarter: (4 - t.quarter) % 4, mirror: !t.mirror });
export const flippedDown = (t: Turn): Turn => ({ quarter: (6 - t.quarter) % 4, mirror: !t.mirror });

/** The screen edge a photo's edge shows on. */
export const shownEdge = (edge: number, t: Turn) => ((t.mirror ? (4 - edge) % 4 : edge) + t.quarter) % 4;

/** Where the top is when not said: up for an outline that stands, left for one lying down. */
export function defaultTop(ring: Point[]): number {
  const xs = ring.map((p) => p.x);
  const ys = ring.map((p) => p.y);
  return Math.max(...ys) - Math.min(...ys) >= Math.max(...xs) - Math.min(...xs) ? 0 : 3;
}

/** The side photos with no outline yet and nothing under way: those a scale or trace can run
 *  on (looked at, and scalable), and what leaves the others out. */
export function generatable(s: ToolShots) {
  const waiting = Object.keys(s.files).filter((v) => s.sheets?.[v] && !s.traces?.[v] && !s.reading?.[v]);
  const ready = waiting.filter((v) => s.sheets![v].seen && hasScale(s.sheets![v]));
  const unseen = waiting.filter((v) => !s.sheets![v].seen).length;
  const unmeasured = waiting.length - ready.length - unseen;
  const left = [unseen && `${unseen} not opened yet`, unmeasured && `${unmeasured} with no caliper length`].filter(Boolean);
  return { ready, left };
}

/** The direction of each photo edge, in its pixels. */
const EDGES = [
  { x: 0, y: -1 },
  { x: 1, y: 0 },
  { x: 0, y: 1 },
  { x: -1, y: 0 },
];

/** The edge a side photo's front face is at: seen from the tool's left it is on the left of an
 *  upright photo, seen from its right on the right. */
export const frontOffset = (s: ToolShots, view: string) => ((view === 'left' ? 3 : 1) + (s.backwards?.[view] ? 2 : 0)) % 4;

/** A ring as (along, across) pairs on the axis through its top, and its reach along it. `back`
 *  says the top is at the far end. */
function lengthways(ring: Point[], top = defaultTop(ring)) {
  const deg = top % 2 ? 0 : 90;
  const uv = ring.map((p) => (deg === 90 ? { u: p.y, v: p.x } : { u: p.x, v: p.y }));
  const lo = Math.min(...uv.map((p) => p.u));
  return { deg, uv, lo, span: Math.max(...uv.map((p) => p.u)) - lo, back: top === 1 || top === 2 };
}

/** The ring's lowest and highest points across, within the slice from `a` to `b` along. */
function across(uv: { u: number; v: number }[], a: number, b: number): [number, number] {
  const vs: number[] = [];
  uv.forEach((p, i) => {
    const q = uv[(i + 1) % uv.length];
    if (p.u >= a && p.u <= b) vs.push(p.v);
    for (const at of [a, b]) {
      if ((p.u - at) * (q.u - at) < 0) vs.push(p.v + ((q.v - p.v) * (at - p.u)) / (q.u - p.u));
    }
  });
  return vs.length ? [Math.min(...vs), Math.max(...vs)] : [0, 0];
}

const SLICES = Array.from({ length: SIDE_STATIONS }, (_, k) => k);
const tenth = (v: number) => Math.round(v * 10) / 10;

/** Take the noise out of a traced edge without flattening a waist or a base: each value becomes
 *  the middle one of it and its two neighbours. */
const even = (values: number[]) =>
  values.map((v, i) => (i > 0 && i < values.length - 1 ? [values[i - 1], v, values[i + 1]].sort((a, b) => a - b)[1] : v));

/** A side outline seen from its top: across it at `f` of the way down (over `half` either
 *  side), front face up, and where its own points are. */
function fromSide(s: ToolShots, view: string, ring: Point[]) {
  const top = s.tops?.[view] ?? defaultTop(ring);
  const along = lengthways(ring, top);
  const front = EDGES[(top + frontOffset(s, view)) % 4];
  const sign = along.deg === 90 ? front.x : front.y;
  const uv = along.uv.map((p) => ({ u: p.u, v: p.v * sign }));
  const turn = (f: number) => (along.back ? 1 - f : f);
  return {
    across: (f: number, half: number) =>
      across(uv, along.lo + (turn(f) - half) * along.span, along.lo + (turn(f) + half) * along.span),
    points: lowerEdge(uv).map((p) => turn((p.u - along.lo) / along.span)),
    length: along.span,
  };
}

/** An end outline from the front photo's left: how far the back face rises at `f` of the width
 *  (over `half` either side) as a part of it, where its own points are, and the tool's height. */
function fromEnd(s: ToolShots, view: string, ring: Point[]) {
  const front = s.tops?.[view] ?? (view === 'top' ? 2 : 0);
  const f = EDGES[front];
  const r = EDGES[(front + (view === 'top' ? 3 : 1)) % 4];
  const uv = ring.map((p) => ({ u: p.x * r.x + p.y * r.y, v: p.x * f.x + p.y * f.y }));
  const lo = Math.min(...uv.map((p) => p.u));
  const width = Math.max(...uv.map((p) => p.u)) - lo;
  const low = Math.min(...uv.map((p) => p.v));
  return {
    rise: (at: number, half: number) =>
      Math.min(1, Math.max(0, (across(uv, lo + (at - half) * width, lo + (at + half) * width)[0] - low) / width)),
    points: lowerEdge(uv).map((p) => (p.u - lo) / width),
    height: Math.max(...uv.map((p) => p.v)) - low,
  };
}

/** A ring's points on its lower edge: the ones the floor is read from. */
const lowerEdge = (uv: { u: number; v: number }[]) => uv.filter((p) => p.v - across(uv, p.u, p.u)[0] < 0.05);

/** Where the views' own lower-edge points are along their length. */
const ownPoints = (views: { points: number[] }[]) =>
  [...new Set(views.flatMap((v) => v.points).map((f) => Math.round(Math.min(1, Math.max(0, f)) * 1000) / 1000))].sort(
    (a, b) => a - b,
  );

/** A traced photo's outline; an end photo's is turned back to lie as the photo does. */
function ringOf(s: ToolShots, view: string): Point[] | null {
  const traced = s.traces?.[view]?.traced;
  const i = traced ? largestOutline(traced.outlines) : null;
  if (i === null) return null;
  const outline = traced!.outlines[i];
  if (view === 'left' || view === 'right') return outline.points;
  const a = (-(outline.aligned_deg ?? 0) * Math.PI) / 180;
  return outline.points.map(({ x, y }) => ({ x: x * Math.cos(a) - y * Math.sin(a), y: x * Math.sin(a) + y * Math.cos(a) }));
}

/** The pocket's strips run along the profile axis turned a quarter; the ends' run left to right. */
function crossFlipped(frontTop: number, deg: number): boolean {
  const top = EDGES[frontTop];
  return deg === 90 ? -top.y > 0 : top.x < 0;
}

/** A side or end photo placed behind a cross section graph. `place` takes the graph's length in mm
 *  along the line, its height and how far up the photo's ground sits, to the SVG transform from
 *  photo mm to graph mm (y down). */
export interface Backdrop {
  id: number;
  width: number;
  height: number;
  place: (length: number, tall: number, base: number) => string;
}

/** The photos that show the two lines' views, and the axis they were read along. */
export function backdrops(s: ToolShots, outline: Point[]): { deg: number; length?: Backdrop; width?: Backdrop } {
  const frontTop = s.tops?.front ?? defaultTop(outline);
  const to = lengthways(outline, frontTop);
  const shown = (views: string[]) => {
    const view = views.find((v) => ringOf(s, v));
    if (!view) return null;
    const trace = s.traces![view];
    const o = trace.traced.outlines[largestOutline(trace.traced.outlines)!];
    return { view, ring: ringOf(s, view)!, o, photo: { id: trace.id, width: trace.traced.photo_mm[0], height: trace.traced.photo_mm[1] } };
  };
  const side = shown(['right', 'left']);
  const end = shown(['top', 'bottom']);
  const matrix = (...m: number[]) => `matrix(${m.join(' ')})`;
  return {
    deg: to.deg,
    length: side
      ? {
          ...side.photo,
          place(length, tall, base) {
            const { view, ring, o } = side;
            const top = s.tops?.[view] ?? defaultTop(ring);
            const along = lengthways(ring, top);
            const front = EDGES[(top + frontOffset(s, view)) % 4];
            const sign = along.deg === 90 ? front.x : front.y;
            const ground = Math.min(...along.uv.map((p) => p.v * sign));
            const k = length / along.span;
            // the side and the front may have their tops at opposite ends of the line
            const [dir, from] = along.back !== to.back ? [-k, length + k * along.lo] : [k, -k * along.lo];
            const y = tall - base + ground;
            const map = along.deg === 90 ? matrix(0, -sign, dir, 0, from, y) : matrix(dir, 0, 0, -sign, from, y);
            return `${map} translate(${-o.origin_mm[0]} ${-o.origin_mm[1]}) rotate(${o.aligned_deg ?? 0})`;
          },
        }
      : undefined,
    width: end
      ? {
          ...end.photo,
          place(length, tall, base) {
            const { view, ring, o } = end;
            const front = s.tops?.[view] ?? (view === 'top' ? 2 : 0);
            const f = EDGES[front];
            const r = EDGES[(front + (view === 'top' ? 3 : 1)) % 4];
            const us = ring.map((p) => p.x * r.x + p.y * r.y);
            const lo = Math.min(...us);
            const k = length / (Math.max(...us) - lo);
            const low = Math.min(...ring.map((p) => p.x * f.x + p.y * f.y));
            const flip = crossFlipped(frontTop, to.deg);
            const [dir, from] = flip ? [-k, length + k * lo] : [k, -k * lo];
            // an end's ring is turned back by the trace's straightening, so its photo is not turned
            const a = (-(o.aligned_deg ?? 0) * Math.PI) / 180;
            const [ox, oy] = o.origin_mm;
            const map = matrix(dir * r.x, -k * f.x, dir * r.y, -k * f.y, from, tall - base + k * low);
            return `${map} translate(${-(ox * Math.cos(a) - oy * Math.sin(a))} ${-(ox * Math.sin(a) + oy * Math.cos(a))})`;
          },
        }
      : undefined,
  };
}

/** What the traced photos say about the pocket under `outline`, the front's, matched from top
 *  to top by fraction of length. Null when no side or end photo is traced. Where two views
 *  disagree the deeper answer is taken, so the tool still goes in. */
export function depthFrom(s: ToolShots, outline: Point[], exact = false) {
  const sides = ['left', 'right'].flatMap((view) => {
    const ring = ringOf(s, view);
    return ring ? [fromSide(s, view, ring)] : [];
  });
  const ends = ['top', 'bottom'].flatMap((view) => {
    const ring = ringOf(s, view);
    return ring ? [fromEnd(s, view, ring)] : [];
  });
  if (!sides.length && !ends.length) return null;
  // as traced: read at the photos' own points; else in even slices with the noise evened out
  const middles = SLICES.map((k) => (k + 0.5) / SIDE_STATIONS);
  const half = exact ? 0 : 0.5 / SIDE_STATIONS;
  const at = exact && sides.length ? ownPoints(sides) : middles;
  const read = sides.map((v) => {
    const spans = at.map((f) => v.across(f, half));
    const ground = Math.min(...spans.map(([lo]) => lo));
    const thickness = spans.map(([lo, hi]) => hi - lo);
    const under = spans.map(([lo]) => lo - ground);
    return exact ? { thickness, under } : { thickness: even(thickness), under: even(under) };
  });
  const frontTop = s.tops?.front ?? defaultTop(outline);
  const to = lengthways(outline, frontTop);
  const slices = at
    .map((f, k) => ({
      u: to.lo + (to.back ? 1 - f : f) * to.span,
      // an end photo alone still says how thick the tool is at most
      thickness_mm: tenth(Math.max(...(read.length ? read.map((v) => v.thickness[k]) : ends.map((e) => e.height)))),
      under: read.length ? tenth(Math.min(...read.map((v) => v.under[k]))) : 0,
    }))
    // a traced tip has no thickness, but its height off the ground is still a point of the floor
    .filter((v) => exact || v.thickness_mm > 0)
    .sort((a, b) => a.u - b.u);
  // the pocket's strips run along the profile axis turned a quarter; the ends' run left to right
  const flipped = crossFlipped(frontTop, to.deg);
  const crossAt = !ends.length ? [] : exact ? ownPoints(ends) : middles;
  const rises = ends.map((e) => crossAt.map((f) => e.rise(f, half)));
  const settled = exact ? rises : rises.map(even);
  const cross = crossAt.map((_, k) => Math.round(Math.min(...settled.map((r) => r[k])) * 1000) / 1000);
  return {
    stations: slices.map(({ u, thickness_mm }): Station => ({ u, thickness_mm })),
    under: slices.map((v) => v.under),
    cross: flipped ? cross.reverse() : cross,
    /** Where across the width each of `cross` was read. */
    crossAt: flipped ? crossAt.map((f) => 1 - f).reverse() : crossAt,
    axisDeg: to.deg,
    sides: sides.length,
    sideLength: sides.length ? Math.max(...sides.map((v) => v.length)) : null,
    toolLength: to.span,
  };
}

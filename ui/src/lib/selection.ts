// Multi-selection and grouping on the 2D plane: which items are picked, which belong together,
// and how a move, turn or resize of the pick changes them. No DOM here, so vitest settles it.

import type { Cut, Label, Placement, Point } from './api';
import {
  normaliseDegrees,
  outlineCentre,
  placementFrame,
  ringAt,
  scaleCut,
  type Interior,
} from './layout';

export type SelectAction = 'all' | 'none' | 'group' | 'ungroup' | 'size' | 'reset' | 'remove';

/** What a menu needs to know about the pick. */
export interface Picked {
  count: number;
  grouped: boolean;
  resized: boolean;
  /** Whether something picked has a place to go back to. */
  moved?: boolean;
  /** Removes the tool's finger hole under the pointer, when there is one. */
  dropHole?: () => void;
}

/** Everything on the plane that can be selected. */
export interface PlaneItems {
  placements: Placement[];
  channels: Cut[];
  labels: Label[];
}

/** A change to the pick: resize and turn about a centre, then shift. */
export interface Transform {
  dx?: number;
  dy?: number;
  deg?: number;
  scale?: number;
}

/** Keys: `t<tool id>`, `c<channel index>` (bin finger hole) and `l<label index>`. */
function groups(items: PlaneItems): Map<string, number | null | undefined> {
  return new Map([
    ...items.placements.map((p) => [`t${p.tool_id}`, p.group] as const),
    ...items.channels.map((c, i) => [`c${i}`, c.group] as const),
    ...items.labels.map((l, i) => [`l${i}`, l.group] as const),
  ]);
}

export function allKeys(items: PlaneItems): Set<string> {
  return new Set(groups(items).keys());
}

/** The keys, grown to the whole of every group they touch. */
export function withGroups(items: PlaneItems, keys: Iterable<string>): Set<string> {
  const of = groups(items);
  const picked = new Set([...keys].filter((k) => of.has(k)));
  const touched = new Set([...picked].map((k) => of.get(k)).filter((g) => g != null));
  for (const [k, g] of of) if (g != null && touched.has(g)) picked.add(k);
  return picked;
}

/** Shift+click: add the item (with its group), or take it out if it is already picked. */
export function toggleKey(items: PlaneItems, selected: Set<string>, key: string): Set<string> {
  const whole = withGroups(items, [key]);
  const out = new Set(selected);
  for (const k of whole) {
    if (selected.has(key)) out.delete(k);
    else out.add(k);
  }
  return out;
}

function mapItems(
  items: PlaneItems,
  picked: (key: string) => boolean,
  change: {
    tool: (p: Placement) => Placement;
    channel: (c: Cut) => Cut;
    label: (l: Label) => Label;
  },
): PlaneItems {
  return {
    placements: items.placements.map((p) => (picked(`t${p.tool_id}`) ? change.tool(p) : p)),
    channels: items.channels.map((c, i) => (picked(`c${i}`) ? change.channel(c) : c)),
    labels: items.labels.map((l, i) => (picked(`l${i}`) ? change.label(l) : l)),
  };
}

/** Group the pick under a new number, or (`join` false) take it out of its groups. */
export function regroup(items: PlaneItems, keys: Set<string>, join: boolean): PlaneItems {
  const group = join ? Math.max(0, ...[...groups(items).values()].map((g) => g ?? 0)) + 1 : null;
  const set = <T>(v: T): T => ({ ...v, group });
  return mapItems(items, (k) => keys.has(k), { tool: set, channel: set, label: set });
}

export function describe(items: PlaneItems, keys: Set<string>): Picked {
  const of = groups(items);
  return {
    count: keys.size,
    grouped: [...keys].some((k) => of.get(k) != null),
    resized: items.placements.some((p) => keys.has(`t${p.tool_id}`) && (p.scale ?? 1) !== 1),
  };
}

/** The picked tools back at their traced size. */
export function originalSize(items: PlaneItems, keys: Set<string>): PlaneItems {
  return {
    ...items,
    placements: items.placements.map((p) =>
      keys.has(`t${p.tool_id}`) ? { ...p, scale: undefined } : p,
    ),
  };
}

/** The board without the picked items; a channel pinned to a removed tool is freed. */
export function removeItems(items: PlaneItems, keys: Set<string>): PlaneItems {
  return {
    placements: items.placements.filter((p) => !keys.has(`t${p.tool_id}`)),
    channels: items.channels
      .filter((_, i) => !keys.has(`c${i}`))
      .map((c) => (c.pinned_to && keys.has(`t${c.pinned_to}`) ? { ...c, pinned_to: null } : c)),
    labels: items.labels.filter((_, i) => !keys.has(`l${i}`)),
  };
}

/** Where a point lands: resized and turned about `centre`, then shifted. */
export function transformPoint(
  p: Point,
  centre: Point,
  { dx = 0, dy = 0, deg = 0, scale = 1 }: Transform,
): Point {
  const cos = Math.cos((deg * Math.PI) / 180);
  const sin = Math.sin((deg * Math.PI) / 180);
  const x = p.x - centre.x;
  const y = p.y - centre.y;
  return {
    x: centre.x + (x * cos - y * sin) * scale + dx,
    y: centre.y + (x * sin + y * cos) * scale + dy,
  };
}

export function bounds(points: Point[]): Interior {
  const xs = points.map((p) => p.x);
  const ys = points.map((p) => p.y);
  return {
    minX: Math.min(...xs),
    minY: Math.min(...ys),
    maxX: Math.max(...xs),
    maxY: Math.max(...ys),
  };
}

/** The shift that brings `box` inside `inner`; `fits` is false when it is too big on an axis. */
export function shiftInside(box: Interior, inner: Interior) {
  const axis = (lo: number, hi: number, min: number, max: number) =>
    hi - lo > max - min ? 0 : Math.max(min - lo, 0) + Math.min(max - hi, 0);
  return {
    dx: axis(box.minX, box.maxX, inner.minX, inner.maxX),
    dy: axis(box.minY, box.maxY, inner.minY, inner.maxY),
    fits: box.maxX - box.minX <= inner.maxX - inner.minX && box.maxY - box.minY <= inner.maxY - inner.minY,
  };
}

/** The placement moved, if need be, so the tool's margin band stays inside the walls. `band`
 *  is the ring the API answered for `from`; the API centres it on the placement, turned or not. */
export function holdInside(p: Placement, band: Point[], from: Placement, inner: Interior) {
  const ring = ringAt(band, from, p);
  const box = bounds(ring);
  const at = outlineCentre(ring);
  const dx = p.x_mm - at.x;
  const dy = p.y_mm - at.y;
  const shift = shiftInside(
    { minX: box.minX + dx, maxX: box.maxX + dx, minY: box.minY + dy, maxY: box.maxY + dy },
    inner,
  );
  return { ...p, x_mm: p.x_mm + shift.dx, y_mm: p.y_mm + shift.dy };
}

/** A resize factor held so that no picked tool leaves the API's 0.1 to 10 times. */
export function limitScale(items: PlaneItems, keys: Set<string>, factor: number): number {
  const at = items.placements.filter((p) => keys.has(`t${p.tool_id}`)).map((p) => p.scale ?? 1);
  return Math.min(Math.max(factor, 0.1, ...at.map((s) => 0.1 / s)), 10, ...at.map((s) => 10 / s));
}

/** Move, turn and resize the picked items about `centre`, as one rigid piece: each tool keeps
 *  its place among the others, so `outlines` are needed. A channel pinned to a picked tool
 *  goes with it. */
export function transformItems(
  items: PlaneItems,
  keys: Set<string>,
  centre: Point,
  transform: Transform,
  outlines: Map<number, Point[]> = new Map(),
): PlaneItems {
  const { deg = 0, scale = 1 } = transform;
  const at = (x: number, y: number) => transformPoint({ x, y }, centre, transform);
  const moved = (x_mm: number, y_mm: number) => {
    const p = at(x_mm, y_mm);
    return { x_mm: p.x, y_mm: p.y };
  };
  const riding = new Set(
    items.channels.flatMap((c, i) => (c.pinned_to && keys.has(`t${c.pinned_to}`) ? [`c${i}`] : [])),
  );
  return mapItems(items, (k) => keys.has(k) || riding.has(k), {
    tool: (p) => {
      const outline = outlines.get(p.tool_id) ?? [];
      const next = {
        ...p,
        rotation_deg: normaliseDegrees(p.rotation_deg + deg),
        ...(scale === 1 ? {} : { scale: (p.scale ?? 1) * scale }),
      };
      // move the tool's own origin, then find the centre that puts it there
      const { origin } = placementFrame(outline, p);
      const to = at(origin.x, origin.y);
      const from = placementFrame(outline, { ...next, x_mm: 0, y_mm: 0 }).origin;
      return { ...next, x_mm: to.x - from.x, y_mm: to.y - from.y };
    },
    channel: (c) => ({
      ...scaleCut(c, scale),
      ...at(c.x, c.y),
      rotation: normaliseDegrees(c.rotation + deg),
    }),
    label: (l) => ({
      ...l,
      ...moved(l.x_mm, l.y_mm),
      rotation_deg: normaliseDegrees(l.rotation_deg + deg),
      size_mm: l.size_mm * scale,
    }),
  });
}

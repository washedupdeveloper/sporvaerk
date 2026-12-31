// The board's pure transitions: adding, updating and removing a placed tool, seeding the
// first one, and which requests omit the grid (a fit) versus keep it. Pinned by vitest so the
// fit-vs-keep rule is not buried in a component.

import { asSent, type BinSaveBody, type Cut, type Placement, type Point, type Label } from './api';
import { cutWithShape, type HoleShape } from './holeShape';
import {
  clampChannelCentre,
  clampPlacement,
  gridCentre,
  halfExtent,
  snapChannelCentre,
  type Grid,
} from './layout';
import { NUDGE_MM, NUDGE_MM_SHIFT, nudgeDelta } from './zoom';

export { NUDGE_MM, NUDGE_MM_SHIFT };

/** The snap choices the board offers: off, or 1 mm / 5 mm cells. */
export const SNAP_STEPS = [0, 1, 5] as const;

/** Replace the placement for that tool, or append it when the tool is not on the board. */
export function upsertPlacement(list: Placement[], p: Placement): Placement[] {
  const i = list.findIndex((q) => q.tool_id === p.tool_id);
  if (i < 0) return [...list, p];
  return list.map((q, k) => (k === i ? p : q));
}

/** Drop a tool from the board; an absent id leaves the list as is. */
export function removePlacement(list: Placement[], toolId: number): Placement[] {
  return list.filter((p) => p.tool_id !== toolId);
}

/** A placement at the grid's centre, clamped to the inset the API reported. With no grid yet
 *  it starts at the origin — a fit request will centre it. */
export function seedPlacement(
  toolId: number,
  grid: Grid | null,
  outline: Point[],
  insetMm: number,
): Placement {
  if (!grid) return { tool_id: toolId, x_mm: 0, y_mm: 0, rotation_deg: 0 };
  const c = gridCentre(grid);
  return clampPlacement(
    { tool_id: toolId, x_mm: c.x, y_mm: c.y, rotation_deg: 0 },
    grid,
    outline,
    insetMm,
  );
}

/** Add a tool to the board. Already placed → the same list back. Alone → the grid's centre.
 *  Otherwise just right of everything already placed (5 mm gap). The caller follows an add
 *  with a fit, which grows the grid to hold the group — clamping to the old grid here would
 *  pull the new tool back on top of the placed one. */
export function addPlacement(
  list: Placement[],
  toolId: number,
  outline: Point[],
  outlines: Map<number, Point[]>,
  grid: Grid | null,
  insetMm: number,
): Placement[] {
  if (list.some((p) => p.tool_id === toolId)) return list;
  if (list.length === 0 || !grid) {
    return [...list, seedPlacement(toolId, grid, outline, insetMm)];
  }
  let right = -Infinity;
  let cy = 0;
  for (const p of list) {
    const half = halfExtent(outlines.get(p.tool_id) ?? [], p.rotation_deg, p.scale);
    right = Math.max(right, p.x_mm + half.x);
    cy += p.y_mm;
  }
  cy /= list.length;
  const half = halfExtent(outline, 0);
  const next: Placement = {
    tool_id: toolId,
    x_mm: right + 5 + half.x,
    y_mm: cy,
    rotation_deg: 0,
  };
  return [...list, next];
}

/**
 * Which grid a request names. `fit` omits it (the API sizes the grid to the placed pockets and
 * centres the group); `keep` sends the current grid so the placements are honoured exactly as
 * sent. Fitting re-centres the group, so it belongs to add / remove / Fit — never to a drag or
 * a turn, which would bounce the tool.
 */
export type RequestMode = 'fit' | 'keep';

export function gridFor(
  mode: RequestMode,
  grid: Grid | null,
): { grid_x: number; grid_y: number } | null {
  if (mode === 'fit' || !grid) return null;
  return { grid_x: grid.x, grid_y: grid.y };
}

/** A drag keeps the grid (the group is not re-centred under the pointer); a turn changes the
 *  room the pocket needs, so it fits — a pocket turned 90 degrees can be wider than the bin. */
export function modeFor(prev: Placement, next: Placement): RequestMode {
  return prev.rotation_deg === next.rotation_deg ? 'keep' : 'fit';
}

function round2(v: number): number {
  return Math.round(v * 100) / 100;
}

/** Snap one coordinate to the nearest multiple of `step`. Step 0 (or an invalid step) leaves
 *  the value free. */
export function snapValue(v: number, step: number): number {
  if (!Number.isFinite(step) || step <= 0) return v;
  return round2(Math.round(v / step) * step);
}

/** Snap both axes of a placement to the step; the id and the quarter turn are kept. */
export function snapPlacement(p: Placement, step: number): Placement {
  return { ...p, x_mm: snapValue(p.x_mm, step), y_mm: snapValue(p.y_mm, step) };
}

/** Snap, then clamp to the interior keep-out. Never the reverse: the clamp must have the last
 *  word at the wall, so a snapped value that lands past the keep-out stops at the keep-out
 *  (off the step) rather than leaving the bin. */
export function snapAndClamp(
  p: Placement,
  grid: Grid,
  outline: Point[],
  insetMm: number,
  step: number,
): Placement {
  return clampPlacement(snapPlacement(p, step), grid, outline, insetMm);
}

/** An arrow key's move for the y-down board frame: 0.5 mm, 2 mm with Shift, clamped to the
 *  keep-out. A key that is not an arrow returns the same placement untouched. */
export function nudgePlacement(
  p: Placement,
  key: string,
  shift: boolean,
  grid: Grid,
  outline: Point[],
  insetMm: number,
): Placement {
  const d = nudgeDelta(key, shift ? NUDGE_MM_SHIFT : NUDGE_MM);
  if (!d) return p;
  return clampPlacement(
    { ...p, x_mm: p.x_mm + d.dx, y_mm: p.y_mm + d.dy },
    grid,
    outline,
    insetMm,
  );
}

/** The board as it is written to the store: the numeric grid (never the "fit" intent — a fit
 *  re-centres the group), the options and the placements. */
export interface BoardSnapshot {
  grid: Grid;
  placements: Placement[];
  height_units: number;
  cutout_depth: number;
  cutout_chamfer: number;
  magnets: boolean;
  stacking_lip: boolean;
  clearance: number;
  /** Material kept between pockets and to the wall, mm. */
  padding: number;
  /** The bin's outer margin, mm: nothing is cut closer to the edge than this. */
  margin_mm: number;
  /** Bin-level finger channels: a scoop that spans several pockets, so it belongs to the board. */
  channels: Cut[];
  /** The bin's own name in the library; empty names it after its tools. */
  name?: string;
  /** Text labels on the bin's top face. */
  labels?: Label[];
  /** The grid stays as it is instead of resizing to its contents. */
  fixed_size?: boolean;
  /** Tools push each other apart. */
  collide?: boolean;
}

/** Two placements lists are the same when every entry matches within 0.01 mm — the API answers
 *  four-decimal coordinates, so an exact compare would call an unchanged board dirty. */
export function samePlacements(a: Placement[], b: Placement[]): boolean {
  if (a.length !== b.length) return false;
  const eps = 0.01;
  return a.every((p, i) => {
    const q = b[i];
    return (
      p.tool_id === q.tool_id &&
      Math.abs(p.x_mm - q.x_mm) <= eps &&
      Math.abs(p.y_mm - q.y_mm) <= eps &&
      p.rotation_deg === q.rotation_deg &&
      (p.scale ?? 1) === (q.scale ?? 1) &&
      (p.group ?? null) === (q.group ?? null)
    );
  });
}

/** Whether two boards would store the same row: grid, options and placements. */
export function sameBoard(a: BoardSnapshot, b: BoardSnapshot): boolean {
  return (
    a.grid.x === b.grid.x &&
    a.grid.y === b.grid.y &&
    a.height_units === b.height_units &&
    a.cutout_depth === b.cutout_depth &&
    a.cutout_chamfer === b.cutout_chamfer &&
    a.magnets === b.magnets &&
    a.stacking_lip === b.stacking_lip &&
    a.clearance === b.clearance &&
    a.padding === b.padding &&
    a.margin_mm === b.margin_mm &&
    !a.fixed_size === !b.fixed_size &&
    a.collide === b.collide &&
    (a.name ?? '') === (b.name ?? '') &&
    samePlacements(a.placements, b.placements) &&
    sameChannels(a.channels, b.channels) &&
    JSON.stringify(a.labels ?? []) === JSON.stringify(b.labels ?? [])
  );
}

/** Two channel lists are the same when they are the same cuts in the same order. */
function sameChannels(a: Cut[], b: Cut[]): boolean {
  if (a.length !== b.length) return false;
  return a.every((c, i) => {
    const d = b[i];
    return (
      c.shape === d.shape &&
      c.x === d.x &&
      c.y === d.y &&
      c.radius === d.radius &&
      c.rotation === d.rotation &&
      (c.depth_override ?? null) === (d.depth_override ?? null) &&
      (c.width ?? null) === (d.width ?? null) &&
      (c.height ?? null) === (d.height ?? null) &&
      (c.pinned_to ?? null) === (d.pinned_to ?? null) &&
      (c.group ?? null) === (d.group ?? null) &&
      (c.corner_radius ?? null) === (d.corner_radius ?? null)
    );
  });
}

/** The request body a board is saved with (POST /api/bins or PUT /api/bins/{id}). */
export function binBody(s: BoardSnapshot): BinSaveBody {
  return {
    grid_x: s.grid.x,
    grid_y: s.grid.y,
    height_units: s.height_units,
    magnets: s.magnets,
    stacking_lip: s.stacking_lip,
    cutout_depth: s.cutout_depth,
    clearance: s.clearance,
    cutout_chamfer: s.cutout_chamfer,
    padding: s.padding,
    margin_mm: s.margin_mm,
    fixed_size: s.fixed_size,
    collide: s.collide,
    placements: asSent(s.placements),
    channels: s.channels,
    name: s.name,
    labels: s.labels ?? [],
  };
}

/** Carry the channels pinned to a tool by that tool's move: the channel turns about the
 *  tool's centre by the rotation delta, shifts by the translation and adds the delta to its
 *  own rotation. A channel pinned to another tool, or a tool that did not move, is untouched
 *  — the tool is never moved by its channel. */
export function carryPinnedChannels(
  channels: Cut[],
  toolId: number,
  from: Placement,
  to: Placement,
): Cut[] {
  const dRot = to.rotation_deg - from.rotation_deg;
  const dx = to.x_mm - from.x_mm;
  const dy = to.y_mm - from.y_mm;
  if (dRot === 0 && dx === 0 && dy === 0) return channels;
  const rad = (dRot * Math.PI) / 180;
  const cos = Math.cos(rad);
  const sin = Math.sin(rad);
  return channels.map((c) => {
    if (c.pinned_to !== toolId) return c;
    const ox = c.x - from.x_mm;
    const oy = c.y - from.y_mm;
    return {
      ...c,
      x: to.x_mm + ox * cos - oy * sin,
      y: to.y_mm + ox * sin + oy * cos,
      rotation: c.rotation + dRot,
    };
  });
}

/** The legacy scoop's size: a 40 x 12 mm stadium, radius 6. */
export const CHANNEL_WIDTH_MM = 40;
export const CHANNEL_HEIGHT_MM = 12;
export const CHANNEL_RADIUS_MM = 6;

export function fingerHoleAt(at: Point, shape: HoleShape): Cut {
  const cut = {
    ...at,
    radius: CHANNEL_RADIUS_MM,
    shape,
    width: shape === 'stadium' ? CHANNEL_WIDTH_MM : null,
    height: shape === 'stadium' ? CHANNEL_HEIGHT_MM : null,
    rotation: 0,
    corner_radius: null,
    depth_override: null,
  };
  return cutWithShape(cut, shape);
}

/** The last drawn pocket containing the point owns a newly placed hole. */
export function pocketAtPoint<T extends { clip: Point[] }>(at: Point, pockets: T[]): T | undefined {
  for (let i = pockets.length - 1; i >= 0; i--) {
    const pocket = pockets[i];
    const ring = pocket.clip;
    if (ring.length < 3) continue;
    let inside = false;
    for (let j = 0; j < ring.length; j++) {
      const a = ring[j];
      const b = ring[(j + 1) % ring.length];
      const cross = (at.x - a.x) * (b.y - a.y) - (at.y - a.y) * (b.x - a.x);
      if (
        Math.abs(cross) < 1e-8 &&
        at.x >= Math.min(a.x, b.x) && at.x <= Math.max(a.x, b.x) &&
        at.y >= Math.min(a.y, b.y) && at.y <= Math.max(a.y, b.y)
      ) return pocket;
      if ((a.y > at.y) !== (b.y > at.y) && at.x < a.x + ((b.x - a.x) * (at.y - a.y)) / (b.y - a.y)) {
        inside = !inside;
      }
    }
    if (inside) return pocket;
  }
}

/** An arrow key's move for a focused channel: 0.5 mm, 2 mm with Shift, clamped to the
 *  keep-out. A key that is not an arrow returns the same channel untouched. */
export function nudgeChannel(
  cut: Cut,
  key: string,
  shift: boolean,
  grid: Grid,
  insetMm: number,
  clamp = true,
): Cut {
  const step = nudgeDelta(key, shift ? NUDGE_MM_SHIFT : NUDGE_MM);
  if (!step) return cut;
  const moved = { ...cut, x: cut.x + step.dx, y: cut.y + step.dy };
  return clamp ? clampChannelCentre(moved, grid, insetMm) : moved;
}

/** Snap a dropped channel's centre to the Snap step, then clamp (the clamp has the last word). */
export function snapAndClampChannel(
  cut: Cut,
  grid: Grid,
  insetMm: number,
  step: number,
): Cut {
  return snapChannelCentre(cut, grid, insetMm, step);
}

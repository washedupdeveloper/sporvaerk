// The hole editor's field rule: which numbers actually shape a cut. A stadium, rectangle or
// rounded square takes its footprint from width x height (radius only sets the default when a
// side is absent); a circle, cylinder or square is sized by radius alone. Showing a radius
// input for a stadium would be a field that changes nothing.

import type { Cut, Point } from './api';

/** True when a cut's footprint is its radius (nothing to edit beyond it). */
export function sizedByRadius(shape: Cut['shape']): boolean {
  return shape === 'circle' || shape === 'cylinder' || shape === 'square';
}

/** The width a cut's editor shows: the explicit width, else the radius-based default. */
export function cutWidth(cut: Cut): number {
  return cut.width && cut.width > 0 ? cut.width : cut.radius * 2;
}

/** The height a cut's editor shows: the explicit height, else the radius-based default. */
export function cutHeight(cut: Cut): number {
  return cut.height && cut.height > 0 ? cut.height : cut.radius * 2;
}

/** A cut's plan corner radius, mirroring the geometry's rule: a square and a rectangle are
 *  sharp, a stadium takes half its short side, a rounded square takes its corner radius or
 *  20 % of the short side, clamped to half. */
export function cutCornerRadius(cut: Cut): number {
  const w = cutWidth(cut);
  const h = cutHeight(cut);
  const short = Math.min(w, h);
  switch (cut.shape) {
    case 'square':
    case 'rectangle':
    case 'filleted_rectangle':
      return 0;
    case 'stadium':
      return short / 2;
    case 'rounded_square':
      return Math.min(Math.max(cut.corner_radius ?? 0.2 * short, 0), short / 2);
    default:
      return 0;
  }
}

/** The plan footprint of a cut as a ring in the bin layout frame: a circle sampled for the
 *  round shapes (circle, cylinder), the rounded rectangle of the extruded shapes (width x
 *  height, corner radius), turned by the cut's rotation about its centre. */
export function cutFootprint(cut: Cut): Point[] {
  const round = cut.shape === 'circle' || cut.shape === 'cylinder';
  const w = cutWidth(cut);
  const h = cutHeight(cut);
  const r = round ? cut.radius : Math.min(cutCornerRadius(cut), Math.min(w, h) / 2);
  const hw = round ? cut.radius : w / 2;
  const hh = round ? cut.radius : h / 2;
  const local: Point[] = [];
  if (r > 0) {
    const arc = (cx: number, cy: number, from: number, to: number) => {
      const steps = 16;
      for (let k = 0; k <= steps; k++) {
        const a = from + ((to - from) * k) / steps;
        local.push({ x: cx + Math.cos(a) * r, y: cy + Math.sin(a) * r });
      }
    };
    arc(hw - r, -hh + r, -Math.PI / 2, 0);
    arc(hw - r, hh - r, 0, Math.PI / 2);
    arc(-hw + r, hh - r, Math.PI / 2, Math.PI);
    arc(-hw + r, -hh + r, Math.PI, (3 * Math.PI) / 2);
  } else {
    local.push(
      { x: -hw, y: -hh },
      { x: hw, y: -hh },
      { x: hw, y: hh },
      { x: -hw, y: hh },
    );
  }
  const rad = ((cut.rotation ?? 0) * Math.PI) / 180;
  const cos = Math.cos(rad);
  const sin = Math.sin(rad);
  const ring = local.map((p) => ({
    x: cut.x + p.x * cos - p.y * sin,
    y: cut.y + p.x * sin + p.y * cos,
  }));
  // consecutive duplicates (an arc's end is the next arc's start) add nothing to a ring
  return ring.filter((p, i) => {
    const q = ring[(i + ring.length - 1) % ring.length];
    return Math.hypot(p.x - q.x, p.y - q.y) > 1e-9;
  });
}

/** A short human label for a cut's shape. */
export function shapeLabel(shape: Cut['shape']): string {
  return shape === 'stadium' ? 'Channel' : shape.replace(/_/g, ' ');
}

/** The seven cut shapes a finger hole can be (sporvaerk_core::CutShape). */
export type HoleShape = Cut['shape'];

export const HOLE_SHAPES: HoleShape[] = [
  'circle',
  'cylinder',
  'square',
  'rectangle',
  'stadium',
  'rounded_square',
  'filleted_rectangle',
];

/** A copy of `cut` with a new shape: the footprint is kept where the shape family allows.
 *  Radius shapes keep the radius and drop the sides; extent shapes take width/height (from
 *  the sides already set, else twice the radius). The corner radius follows the shape: the
 *  radius for a circle, 0 for a square, half the short side for a stadium, unset otherwise. */
export function cutWithShape(cut: Cut, shape: HoleShape): Cut {
  const side = (v: number | null | undefined) => (v && v > 0 ? v : cut.radius * 2);
  const w = side(cut.width);
  const h = side(cut.height);
  if (sizedByRadius(shape)) {
    const corner = shape === 'circle' ? cut.radius : shape === 'square' ? 0 : null;
    return { ...cut, shape, width: null, height: null, corner_radius: corner };
  }
  const corner =
    shape === 'stadium' ? Math.min(w, h) / 2 : shape === 'square' ? 0 : null;
  return { ...cut, shape, width: w, height: h, corner_radius: corner };
}

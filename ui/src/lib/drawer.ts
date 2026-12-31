// The bin view's side drawer: pure summaries for its collapsible sections and the named
// clearance chips. Every value shown comes from what the API or the user typed — no rule
// of the bin lives here.

import { GRID_PITCH_MM, type Grid } from './layout';

/** The drawer's parameter explanations, shown by the "?" help tip beside each label. */
export const PARAM_HINTS = {
  height_units:
    'Each height unit is 7 mm, so 4 units make a 28 mm wall. A taller bin allows a deeper pocket.',
  cutout_depth: "How deep each pocket is cut into the bin. Capped by the bin's height.",
  chamfer:
    "Bevel on the pocket's top edge. 0 leaves it sharp; capped at the pocket depth minus 1 mm.",
  clearance:
    'Space added around every tool outline so the tool drops in and lifts out. A larger gap needs a larger grid.',
  tool_margin:
    'Space kept clear around every tool. Two tools share it, so a 5 mm margin is a 5 mm gap; nothing may overlap it.',
  margin:
    'Space kept clear between the bin edge and anything cut into it. Pockets, channels and holes stop at this line.',
  lip: 'The rim that lets a bin stack on another.',
  magnets: 'Magnet pockets in the base, one per grid cell.',
  turn: 'Turns the tool inside its box. It stays where it lies on the plane.',
} as const;

/** Height units slider: whole Gridfinity units, 2 (the lowest with a pocket) to the tray generator's 20-unit ceiling. */
export const HEIGHT_UNITS_RANGE = { min: 2, max: 20, step: 1 } as const;

/** Clearance slider: 0 to 5 mm in 0.05 mm steps (the chips sit at 0.5..3). */
export const CLEARANCE_RANGE = { min: 0, max: 5, step: 0.05 } as const;

/** Top chamfer slider: 0 to 5 mm in 0.25 mm steps. */
export const CHAMFER_RANGE = { min: 0, max: 5, step: 0.25 } as const;

/** Padding slider: material kept around the pockets, 0 to 10 mm in 0.5 mm steps (the
 *  legacy sidebar's range). */
export const PADDING_RANGE = { min: 0, max: 10, step: 0.5 } as const;

/** Outer margin slider: the space kept clear at the wall, 1 to 20 mm in 0.5 mm steps. */
export const MARGIN_RANGE = { min: 1, max: 20, step: 0.5 } as const;

/** Turn slider: the outline's turn about its centre, -45 to 45 degrees in 0.1 degree steps. */
export const TURN_RANGE = { min: -180, max: 180, step: 0.1 } as const;

/** The pocket depth ceiling the API reported (x-sporvaerk-max-depth-mm), mm, or null. */
export function parseMaxDepth(raw: string | null | undefined): number | null {
  if (raw === null || raw === undefined || raw.trim() === '') return null;
  const n = Number(raw);
  return Number.isFinite(n) && n > 0 ? n : null;
}

/** The cutout depth slider: the API's 5 mm floor up to the ceiling its answer reported.
 *  Until an answer names the ceiling it spans the default 20 mm depth. */
export function depthSlider(ceiling: number | null): { min: number; max: number; step: number } {
  const max = ceiling ?? 20;
  return { min: Math.min(5, max), max, step: 0.25 };
}

/** A field's text as the number a range input shows: clamped into the span, else its min. */
export function sliderValue(text: string | number, span: { min: number; max: number }): number {
  const n = typeof text === 'number' ? text : Number(text);
  if (!Number.isFinite(n)) return span.min;
  return Math.min(span.max, Math.max(span.min, n));
}

function mm(v: number): string {
  return Number.isInteger(v) ? String(v) : v.toFixed(1);
}

/** Dimensions section summary: height units, the outer margin and the grid with its
 *  millimetre size. */
export function dimensionsSummary(
  heightUnits: number,
  grid: Grid | null,
  hasTool: boolean,
  margin = 0,
  /** Set when the grid measures inside the margin: the size is then the usable one. */
  inset: number | null = null,
): string {
  if (!hasTool) return 'no tool';
  const h = Number.isFinite(heightUnits) ? `${mm(heightUnits)} u` : 'height ?';
  const m = Number.isFinite(margin) && margin > 0 ? `outer margin ${mm(margin)} mm · ` : '';
  if (!grid) return `${h} · ${m}grid fits automatically`;
  const w = grid.x * GRID_PITCH_MM - 2 * (inset ?? 0);
  const d = grid.y * GRID_PITCH_MM - 2 * (inset ?? 0);
  const size = `${mm(w)} × ${mm(d)} mm`;
  return `${h} · ${m}${grid.x}×${grid.y} · ${inset === null ? size : `usable ${size}`}`;
}

/** Cutout section summary: depth, clearance, the top chamfer and any tool margin. */
export function cutoutSummary(
  depth: number,
  clearance: number,
  chamfer: number,
  padding = 0,
): string {
  const d = Number.isFinite(depth) ? `${mm(depth)} mm deep` : 'depth ?';
  const c = Number.isFinite(clearance) ? `clearance ${mm(clearance)} mm` : 'clearance ?';
  const ch = !Number.isFinite(chamfer) || chamfer <= 0 ? 'no chamfer' : `chamfer ${mm(chamfer)} mm`;
  const pad =
    !Number.isFinite(padding) || padding <= 0 ? '' : ` · tool margin ${mm(padding)} mm`;
  return `${d} · ${c} · ${ch}${pad}`;
}

/** Base section summary: the stacking lip and the magnets. */
export function baseSummary(lip: boolean, magnets: boolean): string {
  return `${lip ? 'stacking lip' : 'no lip'} · ${magnets ? 'magnets' : 'no magnets'}`;
}

/** Board section summary: placed tools, snap step and the save state. */
export function boardSummary(count: number, snapStep: number, saveState: string): string {
  const tools = `${count} ${count === 1 ? 'tool' : 'tools'}`;
  const snap = snapStep > 0 ? `snap ${snapStep} mm` : 'snap off';
  const save =
    saveState === 'saving' ? 'saving…' : saveState === 'saved' ? 'saved' : saveState === 'failed' ? 'not saved' : '';
  return save ? `${tools} · ${snap} · ${save}` : `${tools} · ${snap}`;
}

/** Tool group's thickness line: the stations the pocket depths come from, read-only — the
 *  profile is measured, not typed. */
export function profileSummary(
  stations: Array<{ u: number; thickness_mm: number }>,
  stepMm: number | null,
): string {
  if (stations.length === 0) return 'no thickness profile — the pocket takes the cutout depth';
  const ts = stations.map((s) => s.thickness_mm);
  const lo = Math.min(...ts);
  const hi = Math.max(...ts);
  const range = lo === hi ? `${mm(lo)} mm` : `${mm(lo)}–${mm(hi)} mm`;
  const step = stepMm !== null && Number.isFinite(stepMm) ? ` · step ${mm(stepMm)} mm` : '';
  return `${stations.length} station${stations.length === 1 ? '' : 's'} · ${range}${step}`;
}

/** Tool section summary: the measured thickness and the profile's station count. */
export function toolSummary(tool: {
  thickness_mm: number | null;
  stations: unknown[];
}): string {
  if (tool.thickness_mm === null && tool.stations.length === 0) return 'no thickness profile';
  const parts: string[] = [];
  if (tool.thickness_mm !== null) parts.push(`thickness ${mm(tool.thickness_mm)} mm`);
  if (tool.stations.length > 0) {
    parts.push(`${tool.stations.length} station${tool.stations.length === 1 ? '' : 's'}`);
  }
  return parts.join(' · ');
}

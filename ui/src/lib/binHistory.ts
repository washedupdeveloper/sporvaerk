// The bin editor's undo/redo: a snapshot of the board (grid, placements, channels and the
// bin options) per committed change, over the shared 50-entry history (lib/history.ts).
// The board is state the component already holds, so a snapshot is that state; undo and
// redo hand the caller the state to apply. Pure, no DOM, so vitest settles it in node.

import type { Cut, Placement } from './api';
import {
  canRedo,
  canUndo,
  current,
  record,
  redo,
  startHistory,
  undo,
  type History,
} from './history';
import type { Grid } from './layout';
import type { BoardSnapshot } from './layoutState';

/** The board as an undoable snapshot: every field the stored bin carries. */
/** A board as Undo restores it: with each placed tool's finger holes, which live on the tool. */
export type BoardState = BoardSnapshot & { holes?: [number, Cut[]][] };

export type BoardHistory = History<BoardState | null>;

/** A history holding the board the editor opened on (no undo yet). */
export function startBoardHistory(initial: BoardState): BoardHistory {
  return startHistory(initial);
}

/** Record a committed board change: the redo tail is dropped, the cursor lands on it. */
export function recordBoard(h: BoardHistory, value: BoardState): BoardHistory {
  return record(h, value);
}

/** Step back one entry, or null when there is none (the caller keeps its history). */
export function undoBoard(h: BoardHistory): BoardHistory | null {
  return undo(h);
}

/** Step forward one entry, or null when there is none. */
export function redoBoard(h: BoardHistory): BoardHistory | null {
  return redo(h);
}

export function canUndoBoard(h: BoardHistory): boolean {
  return canUndo(h);
}

export function canRedoBoard(h: BoardHistory): boolean {
  return canRedo(h);
}

/** Record a discarded (empty) board: the entry before it is the board New bin removed. */
export function recordDiscard(h: BoardHistory): BoardHistory {
  return record(h, null);
}

/** The board the cursor is on; null on a discarded entry. */
export function currentBoard(h: BoardHistory): BoardState | null {
  return current(h);
}

/** Two boards are the same board when nothing a user can see changed: exact compare. */
export function sameBoardState(a: BoardState, b: BoardState): boolean {
  if (a.grid.x !== b.grid.x || a.grid.y !== b.grid.y) return false;
  if (a.height_units !== b.height_units) return false;
  if (a.cutout_depth !== b.cutout_depth || a.cutout_chamfer !== b.cutout_chamfer) return false;
  if (a.magnets !== b.magnets || a.stacking_lip !== b.stacking_lip) return false;
  if (a.clearance !== b.clearance || a.padding !== b.padding) return false;
  if (a.margin_mm !== b.margin_mm || (a.name ?? '') !== (b.name ?? '')) return false;
  if (!a.fixed_size !== !b.fixed_size || a.collide !== b.collide) return false;
  if (JSON.stringify(a.holes) !== JSON.stringify(b.holes)) return false;
  if (JSON.stringify(a.labels ?? []) !== JSON.stringify(b.labels ?? [])) return false;
  return sameCuts(a.placements, b.placements) && sameChannels(a.channels, b.channels);
}

type PlacementLike = Placement;
type CutLike = Cut;

function sameCuts(a: PlacementLike[], b: PlacementLike[]): boolean {
  if (a.length !== b.length) return false;
  return a.every(
    (p, i) =>
      p.tool_id === b[i].tool_id &&
      p.x_mm === b[i].x_mm &&
      p.y_mm === b[i].y_mm &&
      p.rotation_deg === b[i].rotation_deg &&
      (p.scale ?? 1) === (b[i].scale ?? 1) &&
      (p.group ?? null) === (b[i].group ?? null),
  );
}

function sameChannels(a: CutLike[], b: CutLike[]): boolean {
  if (a.length !== b.length) return false;
  return a.every((c, i) => {
    const d = b[i];
    return (
      c.shape === d.shape &&
      c.x === d.x &&
      c.y === d.y &&
      c.radius === d.radius &&
      c.rotation === d.rotation &&
      (c.width ?? null) === (d.width ?? null) &&
      (c.height ?? null) === (d.height ?? null) &&
      (c.depth_override ?? null) === (d.depth_override ?? null) &&
      (c.corner_radius ?? null) === (d.corner_radius ?? null) &&
      (c.group ?? null) === (d.group ?? null)
    );
  });
}

export type { Grid };

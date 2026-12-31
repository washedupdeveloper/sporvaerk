// Shared tool selection and entry intent for the bin view: one list of tools with outlines
// (ticked = placed in this bin, active = shown in the per-tool settings), and one session
// descriptor so switching the active tool never reloads or replaces the board.

import { INSTANCE, realId, type BinResult, type Placement, type Point, type SavedBin } from './api';
import type { Grid } from './layout';
import { addPlacement } from './layoutState';

/** A tool can be cut into a bin once its outline has at least three vertices. */
export function hasOutline(tool: { outline: Point[] }): boolean {
  return tool.outline.length >= 3;
}

/** Number each copy of a tool after its first into the placement's id (see `realId`). */
export function withInstances(placements: Placement[]): Placement[] {
  const seen = new Map<number, number>();
  return placements.map((p) => {
    const id = realId(p.tool_id);
    const n = seen.get(id) ?? 0;
    seen.set(id, n + 1);
    const tool_id = id + n * INSTANCE;
    return tool_id === p.tool_id ? p : { ...p, tool_id };
  });
}

/** The board with `count` copies of a tool: new ones are added, the newest leave first. */
export function withCount(
  placements: Placement[],
  toolId: number,
  count: number,
  outlines: Map<number, Point[]>,
  grid: Grid | null,
  insetMm: number,
): Placement[] {
  const mine = placements.filter((p) => realId(p.tool_id) === toolId);
  let next = placements.filter((p) => !mine.slice(count).includes(p));
  const outline = outlines.get(toolId) ?? [];
  for (let n = mine.length; n < count; n += 1) {
    const id = toolId + n * INSTANCE;
    next = addPlacement(next, id, outline, new Map(outlines).set(id, outline), grid, insetMm);
  }
  return next;
}

/** Whether a tool is currently placed in this bin (its checkbox is ticked). */
export function isToolInBin(placements: Placement[], toolId: number): boolean {
  return placements.some((p) => p.tool_id === toolId);
}

/** The drawer's Tools rows: only tools with an outline, carrying distinct placed and active flags. */
export function buildToolRows<T extends { id: number; outline: Point[] }>(
  tools: T[],
  placements: Placement[],
  activeId: number | null,
) {
  return tools.filter(hasOutline).map((tool) => ({
    tool,
    placed: isToolInBin(placements, tool.id),
    count: placements.filter((p) => realId(p.tool_id) === tool.id).length,
    active: tool.id === activeId,
  }));
}

/**
 * Add a tool to the board (checkbox tick or row click) or activate an already-placed row,
 * without reloading or replacing the board.
 */
export function addToolToBoard(
  placements: Placement[],
  toolId: number,
  activeId: number | null,
  outlines: Map<number, Point[]>,
  grid: Grid | null,
  insetMm: number,
  activate = false,
) {
  if (isToolInBin(placements, toolId)) {
    return activate
      ? { kind: 'activate' as const, placements, activeId: toolId }
      : { kind: 'noop' as const, placements, activeId };
  }
  const outline = outlines.get(toolId) ?? [];
  if (outline.length < 3) {
    return { kind: 'noop' as const, placements, activeId };
  }
  return {
    kind: 'fit' as const,
    placements: addPlacement(placements, toolId, outline, outlines, grid, insetMm),
    activeId:
      activate || activeId === null || !isToolInBin(placements, activeId) ? toolId : activeId,
  };
}

/** Keep active on a placed tool when undo/redo restores a non-empty board. */
export function activeForPlacements(
  placements: Placement[],
  activeId: number | null,
): number | null {
  if (placements.length === 0) return activeId;
  if (activeId !== null && isToolInBin(placements, activeId)) return activeId;
  return realId(placements[0].tool_id);
}

/** How a keyed bin session opens or resumes across view stops. */
export type BinStart =
  | { kind: 'tool'; toolId: number }
  | { kind: 'saved'; binId: number; toolId: number }
  | { kind: 'new'; toolIds: number[]; activeId: number }
  | { kind: 'traced'; toolId: number; bin: BinResult };

export function startFromSavedBin(
  bin: Pick<SavedBin, 'id' | 'placements'>,
  tools: { id: number }[],
) {
  const first = bin.placements.find((p) => tools.some((t) => t.id === p.tool_id));
  return first ? { kind: 'saved' as const, binId: bin.id, toolId: first.tool_id } : null;
}

export function startFromNewBin(
  pickedIds: number[],
  tools: { id: number; outline: Point[] }[],
) {
  const available = tools.filter(hasOutline);
  const validIds = pickedIds.filter((id) => available.some((t) => t.id === id));
  const activeId = validIds[0] ?? available[0]?.id ?? tools[0]?.id ?? null;
  return activeId === null ? null : { kind: 'new' as const, toolIds: validIds, activeId };
}

/** Initial placements for a fresh new bin started from Home with pre-selected tools. */
export function seedNewBinPlacements(
  toolIds: number[],
  outlines: Map<number, Point[]>,
  insetMm: number,
): Placement[] {
  return toolIds.reduce<Placement[]>((list, id) => {
    const outline = outlines.get(id) ?? [];
    return outline.length < 3
      ? list
      : addPlacement(list, id, outline, outlines, { x: 1, y: 1 }, insetMm);
  }, []);
}

let pendingBinWrites: Promise<void> = Promise.resolve();

/** Serialise every bin store write (create, update, delete) across view mounts. */
export function queueBinWrite(task: () => Promise<void>): Promise<void> {
  const next = pendingBinWrites.then(task, task);
  pendingBinWrites = next.catch(() => {});
  return next;
}

/** Wait for every queued bin store write to settle. */
export function flushBinWrites(): Promise<void> {
  return pendingBinWrites;
}

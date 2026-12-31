import { describe, expect, it } from 'vitest';
import type { Placement, Point } from './api';
import {
  activeForPlacements,
  addToolToBoard,
  buildToolRows,
  flushBinWrites,
  hasOutline,
  isToolInBin,
  queueBinWrite,
  seedNewBinPlacements,
  startFromNewBin,
  startFromSavedBin,
  withCount,
  withInstances,
} from './binTools';

const rect = (w: number, h: number): Point[] => [
  { x: -w / 2, y: -h / 2 },
  { x: w / 2, y: -h / 2 },
  { x: w / 2, y: h / 2 },
  { x: -w / 2, y: h / 2 },
];

const p = (tool_id: number, x_mm = 42, y_mm = 42, rotation_deg = 0): Placement => ({
  tool_id,
  x_mm,
  y_mm,
  rotation_deg,
});

const outlines = new Map<number, Point[]>([
  [1, rect(40, 20)],
  [2, rect(50, 24)],
  [3, rect(30, 18)],
  [4, [{ x: 0, y: 0 }]],
]);

const tools = [
  { id: 1, name: 'pliers', outline: rect(40, 20) },
  { id: 2, name: 'driver', outline: rect(50, 24) },
  { id: 3, name: 'knife', outline: rect(30, 18) },
  { id: 4, name: 'bare', outline: [] as Point[] },
];

const grid = { x: 3, y: 4 };

describe('Tools section rows', () => {
  it('lists only outlined tools and separates placed from active state', () => {
    expect(hasOutline(tools[0])).toBe(true);
    expect(hasOutline(tools[3])).toBe(false);
    expect(
      buildToolRows(tools, [p(1), p(2)], 2).map((r) => ({
        id: r.tool.id,
        placed: r.placed,
        active: r.active,
      })),
    ).toEqual([
      { id: 1, placed: true, active: false },
      { id: 2, placed: true, active: true },
      { id: 3, placed: false, active: false },
    ]);
  });

  it.each([
    ['tick unplaced keeps active', [p(1, 63, 84)], 2, 1, grid, false, 'fit', [1, 2], 1],
    ['tick onto empty activates', [], 2, 1, null, false, 'fit', [2], 2],
    ['tick placed is noop', [p(1, 40, 84)], 1, 1, grid, false, 'noop', [1], 1],
    ['click placed activates only', [p(1, 40, 84), p(2, 95, 84)], 2, 1, grid, true, 'activate', [1, 2], 2],
    ['click unplaced fits and activates', [p(1, 40, 84)], 3, 1, grid, true, 'fit', [1, 3], 3],
    ['tick bare tool is noop', [p(1, 40, 84)], 4, 1, grid, false, 'noop', [1], 1],
    ['click bare tool is noop', [p(1, 40, 84)], 4, 1, grid, true, 'noop', [1], 1],
  ] as const)(
    'addToolToBoard: %s',
    (_label, current, toolId, activeId, g, activate, kind, expectedIds, expectedActive) => {
      const res = addToolToBoard([...current], toolId, activeId, outlines, g, 2.6, activate);
      expect(res.kind).toBe(kind);
      expect(res.placements.map((q) => q.tool_id)).toEqual(expectedIds);
      expect(res.activeId).toBe(expectedActive);
      if (kind === 'activate') expect(res.placements).toEqual(current);
    },
  );
});

describe('Removal and undo active selection', () => {

  it.each([
    [[p(1), p(2)], 2, 2],
    [[p(1)], 2, 1],
    [[], 2, 2],
  ] as const)('activeForPlacements(%j, %s) -> %s', (placed, activeId, expected) => {
    expect(activeForPlacements([...placed], activeId)).toBe(expected);
  });
});

describe('Home entry and write queue', () => {
  it.each([
    [[2, 3], tools, { kind: 'new', toolIds: [2, 3], activeId: 2 }],
    [[1], tools, { kind: 'new', toolIds: [1], activeId: 1 }],
    [[], tools, { kind: 'new', toolIds: [], activeId: 1 }],
    [[4], tools, { kind: 'new', toolIds: [], activeId: 1 }],
    [[], [], null],
  ] as const)('startFromNewBin(%j)', (picked, list, expected) => {
    expect(startFromNewBin([...picked], [...list])).toEqual(expected);
  });

  it.each([
    [[], []],
    [[1], [1]],
    [[1, 2], [1, 2]],
    [[4, 2], [2]],
  ] as const)('seedNewBinPlacements(%j)', (ids, expected) => {
    expect(seedNewBinPlacements([...ids], outlines, 2.6).map((q) => q.tool_id)).toEqual(expected);
  });

  it.each([
    [{ id: 9, placements: [p(4), p(2), p(3)] }, [{ id: 2 }, { id: 3 }], { kind: 'saved', binId: 9, toolId: 2 }],
    [{ id: 9, placements: [p(99)] }, [{ id: 2 }], null],
  ] as const)('startFromSavedBin', (bin, list, expected) => {
    expect(startFromSavedBin({ id: bin.id, placements: [...bin.placements] }, [...list])).toEqual(
      expected,
    );
  });

  it('serialises bin writes and lets readers await in-flight flushes across mounts', async () => {
    const events: string[] = [];
    let releaseFirst!: () => void;
    const gate = new Promise<void>((resolve) => {
      releaseFirst = resolve;
    });
    const w1 = queueBinWrite(async () => {
      events.push('w1:start');
      await gate;
      events.push('w1:done');
    });
    const w2 = queueBinWrite(async () => {
      events.push('w2:done');
    });
    const reader = flushBinWrites().then(() => {
      events.push('read');
    });
    releaseFirst();
    await Promise.all([w1, w2, reader]);
    expect(events).toEqual(['w1:start', 'w1:done', 'w2:done', 'read']);
  });
});

describe('copies of a tool', () => {
  const at = (tool_id: number, x_mm = 0) => ({ tool_id, x_mm, y_mm: 0, rotation_deg: 0 });
  const square = [
    { x: 0, y: 0 },
    { x: 10, y: 0 },
    { x: 10, y: 10 },
  ];
  const outlines = new Map([[3, square]]);

  it('adds copies under their own ids, to the right of the rest', () => {
    const next = withCount([at(3, 20)], 3, 3, outlines, { x: 2, y: 2 }, 5);
    expect(next.map((p) => p.tool_id)).toEqual([3, 1_000_003, 2_000_003]);
    expect(next[2].x_mm).toBeGreaterThan(next[1].x_mm);
  });

  it('removes the newest first and leaves other tools alone', () => {
    const list = [at(3), at(4), at(1_000_003)];
    expect(withCount(list, 3, 1, outlines, null, 0)).toEqual([at(3), at(4)]);
    expect(withCount(list, 3, 0, outlines, null, 0)).toEqual([at(4)]);
  });

  it('numbers repeated tools from a saved bin', () => {
    expect(withInstances([at(3), at(3)]).map((p) => p.tool_id)).toEqual([3, 1_000_003]);
  });
});

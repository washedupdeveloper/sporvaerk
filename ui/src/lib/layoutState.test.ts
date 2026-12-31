import { describe, expect, it } from 'vitest';
import type { Cut, Placement, Point } from './api';
import { cutInToolFrame, cutOnPlane, placedPoints, placementFrame } from './layout';
import {
  addPlacement,
  binBody,
  carryPinnedChannels,
  fingerHoleAt,
  gridFor,
  nudgeChannel,
  pocketAtPoint,
  snapAndClampChannel,
  modeFor,
  nudgePlacement,
  removePlacement,
  sameBoard,
  samePlacements,
  seedPlacement,
  snapAndClamp,
  snapPlacement,
  snapValue,
  upsertPlacement,
  type BoardSnapshot,
} from './layoutState';

const rect = (w: number, h: number): Point[] => [
  { x: -w / 2, y: -h / 2 },
  { x: w / 2, y: -h / 2 },
  { x: w / 2, y: h / 2 },
  { x: -w / 2, y: h / 2 },
];

const p = (id: number, x: number, y: number, rot = 0): Placement => ({
  tool_id: id,
  x_mm: x,
  y_mm: y,
  rotation_deg: rot,
});

describe('upsertPlacement', () => {
  it('appends a tool that is not on the board', () => {
    expect(upsertPlacement([], p(1, 10, 10))).toEqual([p(1, 10, 10)]);
  });

  it('replaces the entry in place, keeping order', () => {
    const list = [p(1, 10, 10), p(2, 20, 20), p(3, 30, 30)];
    const out = upsertPlacement(list, p(2, 55, 66, 90));
    expect(out.map((q) => q.tool_id)).toEqual([1, 2, 3]);
    expect(out[1]).toEqual(p(2, 55, 66, 90));
    expect(list[1]).toEqual(p(2, 20, 20));
  });
});

describe('removePlacement', () => {
  it('drops the tool and leaves the rest in order', () => {
    expect(removePlacement([p(1, 1, 1), p(2, 2, 2)], 1)).toEqual([p(2, 2, 2)]);
  });

  it('removing an absent id leaves the same list', () => {
    const list = [p(1, 1, 1)];
    expect(removePlacement(list, 9)).toEqual(list);
  });
});

describe('seedPlacement', () => {
  it('centres on the grid, clamped to the inset', () => {
    expect(seedPlacement(1, { x: 3, y: 4 }, rect(40, 20), 2.6)).toEqual(p(1, 63, 84));
  });

  it('a tool wider than the interior is centred', () => {
    expect(seedPlacement(1, { x: 3, y: 4 }, rect(200, 20), 2.6).x_mm).toBe(63);
  });

  it('with no grid yet the placement starts at the origin (the fit will centre it)', () => {
    expect(seedPlacement(1, null, rect(40, 20), 2.6)).toEqual(p(1, 0, 0));
  });
});

describe('addPlacement', () => {
  const outlines = new Map<number, Point[]>([
    [1, rect(40, 20)],
    [2, rect(40, 20)],
  ]);

  it('places the first tool on the grid centre', () => {
    expect(addPlacement([], 1, rect(40, 20), outlines, { x: 3, y: 4 }, 2.6)).toEqual([p(1, 63, 84)]);
  });

  it('places the next tool just right of the group', () => {
    // 5 x 4 grid = 210 x 168: tool 1 spans x 43..83, the new one starts at 88 and is 40 wide
    const list = [p(1, 63, 84)];
    const out = addPlacement(list, 2, rect(40, 20), outlines, { x: 5, y: 4 }, 2.6);
    expect(out).toHaveLength(2);
    expect(out[1].x_mm).toBe(108);
    expect(out[1].y_mm).toBe(84);
    expect(out[1].rotation_deg).toBe(0);
  });

  it('does not clamp the new tool back into the old grid: the fit grows it instead', () => {
    // 3 x 4 grid = 126 wide: tool 1 at 63 spans 43..83; the new one goes to 83 + 5 + 20 = 108,
    // past the 123.4 keep-out clamp, so the following fit can widen the bin instead of
    // letting the new tool land on top of tool 1
    const list = [p(1, 63, 84)];
    const out = addPlacement(list, 2, rect(40, 20), outlines, { x: 3, y: 4 }, 2.6);
    expect(out[1].x_mm).toBe(108);
  });

  it('a tool already on the board is a no-op: the same list comes back', () => {
    const list = [p(1, 63, 84)];
    expect(addPlacement(list, 1, rect(40, 20), outlines, { x: 3, y: 4 }, 2.6)).toBe(list);
  });

  it('with no grid yet the first tool starts at the origin', () => {
    expect(addPlacement([], 1, rect(40, 20), outlines, null, 0)).toEqual([p(1, 0, 0)]);
  });
});

describe('gridFor', () => {
  it('a fit names no grid; a keep names the current one', () => {
    expect(gridFor('fit', { x: 3, y: 4 })).toBeNull();
    expect(gridFor('keep', { x: 3, y: 4 })).toEqual({ grid_x: 3, grid_y: 4 });
  });

  it('with no grid yet even a keep names none', () => {
    expect(gridFor('keep', null)).toBeNull();
  });
});

describe('modeFor', () => {
  it('a drag keeps the grid and a turn fits it', () => {
    expect(modeFor(p(1, 10, 10, 0), p(1, 40, 10, 0))).toBe('keep');
    expect(modeFor(p(1, 10, 10, 0), p(1, 10, 10, 90))).toBe('fit');
  });
});

describe('snapValue', () => {
  it('snaps to the nearest multiple of the step', () => {
    expect(snapValue(63.4, 1)).toBe(63);
    expect(snapValue(63.4, 5)).toBe(65);
    expect(snapValue(63.0, 5)).toBe(65);
    expect(snapValue(2.5, 5)).toBe(5);
  });

  it('step 0 and a negative step leave the value alone', () => {
    expect(snapValue(63.4, 0)).toBe(63.4);
    expect(snapValue(0.123, 0)).toBe(0.123);
    expect(snapValue(63.4, -1)).toBe(63.4);
  });
});

describe('snapPlacement', () => {
  it('snaps both axes and keeps the id and turn', () => {
    const out = snapPlacement(p(2, 63.4, 84.6, 90), 5);
    expect(out).toEqual(p(2, 65, 85, 90));
  });

  it('returns a new object and leaves the input untouched', () => {
    const input = p(1, 63.4, 84.6);
    const out = snapPlacement(input, 1);
    expect(out).not.toBe(input);
    expect(input.x_mm).toBe(63.4);
  });
});

describe('snapAndClamp', () => {
  const grid = { x: 3, y: 4 }; // 126 x 168
  const o = rect(40, 20);

  it('snaps then clamps: at the wall the clamp wins', () => {
    // interior max x for a 40-wide tool is 123.4 - 20 = 103.4; 104 snaps to 105 then clamps
    expect(snapAndClamp(p(1, 104, 84), grid, o, 2.6, 5)).toMatchObject({ x_mm: 103.4 });
  });

  it('a snapped placement inside the interior stays on the step', () => {
    expect(snapAndClamp(p(1, 62, 83), grid, o, 2.6, 5)).toMatchObject({ x_mm: 60, y_mm: 85 });
  });

  it('step 0 is the plain inset clamp', () => {
    expect(snapAndClamp(p(1, 62.34, 83.21), grid, o, 2.6, 0)).toMatchObject({ x_mm: 62.34, y_mm: 83.21 });
  });

  it('a tool wider than the interior is centred through the snap path', () => {
    expect(snapAndClamp(p(1, 10, 10), grid, rect(200, 20), 2.6, 5).x_mm).toBe(63);
  });
});

describe('nudgePlacement', () => {
  const grid = { x: 3, y: 4 };
  const o = rect(40, 20);

  it('moves 0.5 mm, 2 mm with Shift, in the y-down frame', () => {
    expect(nudgePlacement(p(1, 63, 84), 'ArrowRight', false, grid, o, 2.6)).toMatchObject({ x_mm: 63.5, y_mm: 84 });
    expect(nudgePlacement(p(1, 63, 84), 'ArrowRight', true, grid, o, 2.6)).toMatchObject({ x_mm: 65, y_mm: 84 });
    expect(nudgePlacement(p(1, 63, 84), 'ArrowUp', false, grid, o, 2.6)).toMatchObject({ x_mm: 63, y_mm: 83.5 });
    expect(nudgePlacement(p(1, 63, 84), 'ArrowDown', false, grid, o, 2.6)).toMatchObject({ x_mm: 63, y_mm: 84.5 });
    expect(nudgePlacement(p(1, 63, 84), 'ArrowLeft', false, grid, o, 2.6).y_mm).toBe(84);
  });

  it('stops at the keep-out instead of leaving the interior', () => {
    // interior max x 103.4, min y 12.6
    expect(nudgePlacement(p(1, 103.4, 84), 'ArrowRight', true, grid, o, 2.6).x_mm).toBe(103.4);
    expect(nudgePlacement(p(1, 63, 12.6), 'ArrowUp', true, grid, o, 2.6).y_mm).toBe(12.6);
  });

  it('a non-arrow key changes nothing', () => {
    const input = p(1, 63, 84);
    expect(nudgePlacement(input, 'a', false, grid, o, 2.6)).toBe(input);
  });
});

describe('samePlacements', () => {
  it('treats a replayed placement within 0.01 mm as the same', () => {
    expect(samePlacements([p(1, 63, 84)], [p(1, 63.005, 84)])).toBe(true);
    expect(samePlacements([p(1, 63, 84)], [p(1, 63.02, 84)])).toBe(false);
  });

  it('order, tool and turn all matter', () => {
    expect(samePlacements([p(1, 1, 1), p(2, 2, 2)], [p(2, 2, 2), p(1, 1, 1)])).toBe(false);
    expect(samePlacements([p(1, 1, 1, 0)], [p(1, 1, 1, 90)])).toBe(false);
    expect(samePlacements([p(1, 1, 1)], [p(2, 1, 1)])).toBe(false);
    expect(samePlacements([p(1, 1, 1)], [])).toBe(false);
  });
});

const board = (): BoardSnapshot => ({
  grid: { x: 3, y: 4 },
  placements: [p(1, 63, 84)],
  height_units: 4,
  cutout_depth: 20,
  cutout_chamfer: 0,
  magnets: true,
  stacking_lip: true,
  clearance: 1,
  padding: 0,
  margin_mm: 5,
  channels: [],
});

describe('sameBoard', () => {
  it('an identical board is the same', () => {
    expect(sameBoard(board(), board())).toBe(true);
  });

  it('a moved placement, a grid or an option differs', () => {
    expect(sameBoard(board(), { ...board(), placements: [p(1, 63, 90)] })).toBe(false);
    expect(sameBoard(board(), { ...board(), grid: { x: 3, y: 5 } })).toBe(false);
    expect(sameBoard(board(), { ...board(), height_units: 5 })).toBe(false);
    expect(sameBoard(board(), { ...board(), magnets: false })).toBe(false);
    expect(sameBoard(board(), { ...board(), clearance: 0.5 })).toBe(false);
    expect(sameBoard(board(), { ...board(), margin_mm: 8 })).toBe(false);
  });
});

describe('binBody', () => {
  it('names the numeric grid and copies every option and placement', () => {
    const s: BoardSnapshot = { ...board(), placements: [p(1, 63, 84, 90)] };
    const body = binBody(s);
    expect(body.grid_x).toBe(3);
    expect(body.grid_y).toBe(4);
    expect(body.height_units).toBe(4);
    expect(body.cutout_depth).toBe(20);
    expect(body.margin_mm).toBe(5);
    expect(body.clearance).toBe(1);
    expect(body.magnets).toBe(true);
    expect(body.placements).toEqual([p(1, 63, 84, 90)]);
  });
});

describe('carryPinnedChannels', () => {
  const from: Placement = { tool_id: 5, x_mm: 42, y_mm: 126, rotation_deg: 0 };
  const cut: Cut = {
    x: 42,
    y: 200,
    radius: 6,
    shape: 'stadium',
    width: 40,
    height: 12,
    rotation: 0,
    corner_radius: null,
    depth_override: null,
  };

  it('leaves a free channel where it is', () => {
    const moved = carryPinnedChannels([cut], 5, from, { ...from, x_mm: 50, y_mm: 136 });
    expect(moved[0]).toBe(cut);
  });

  it('shifts a channel pinned to the tool with it', () => {
    const pinned = { ...cut, pinned_to: 5 };
    const [c] = carryPinnedChannels([pinned], 5, from, { ...from, x_mm: 50, y_mm: 136 });
    expect(c.x).toBeCloseTo(50, 6);
    expect(c.y).toBeCloseTo(210, 6);
    expect(c.rotation).toBe(0);
  });

  it('turns a pinned channel about the tool centre and turns its own angle', () => {
    const pinned = { ...cut, pinned_to: 5 };
    // 74 mm below the tool centre: a clockwise quarter turn puts it 74 mm to the left
    const [c] = carryPinnedChannels([pinned], 5, from, { ...from, rotation_deg: 90 });
    expect(c.x).toBeCloseTo(42 - 74, 6);
    expect(c.y).toBeCloseTo(126, 6);
    expect(c.rotation).toBe(90);
  });

  it('leaves a channel pinned to another tool alone', () => {
    const pinned = { ...cut, pinned_to: 4 };
    const [c] = carryPinnedChannels([pinned], 5, from, { ...from, x_mm: 50 });
    expect(c).toBe(pinned);
  });
});

describe('finger holes on the plane', () => {
  const outline = [
    { x: 10, y: 20 },
    { x: 42, y: 21 },
    { x: 12, y: 37 },
  ];
  const placement = p(7, 38, 32, 37);
  const frame = placementFrame(outline, placement);
  const ring = placedPoints(outline, placement);

  it('uses the pocket ring for ownership, including its edge and draw order', () => {
    const pockets = [{ p: placement, clip: ring }, { p: p(9, 38, 32, 37), clip: ring }];
    const inside = {
      x: (ring[0].x + ring[1].x + ring[2].x) / 3,
      y: (ring[0].y + ring[1].y + ring[2].y) / 3,
    };
    expect(pocketAtPoint(inside, pockets)?.p.tool_id).toBe(9);
    expect(pocketAtPoint(ring[0], pockets)?.p.tool_id).toBe(9);
    expect(pocketAtPoint({ x: 30, y: 42 }, pockets)).toBeUndefined();
  });

  it('stores the centre and angle in the rotated tool frame and draws them back in the bin', () => {
    const hole = { ...fingerHoleAt(ring[0], 'rectangle'), rotation: 15 };
    const local = cutInToolFrame(hole, frame);
    expect(local.x).toBeCloseTo(outline[0].x);
    expect(local.y).toBeCloseTo(outline[0].y);
    expect(local.rotation).toBe(338);
    const drawn = cutOnPlane(local, frame);
    expect(drawn.x).toBeCloseTo(hole.x);
    expect(drawn.y).toBeCloseTo(hole.y);
    expect(drawn.rotation).toBe(15);
    const moved = cutOnPlane(local, placementFrame(outline, p(7, 48, 32, 37)));
    expect(moved.x).toBeCloseTo(hole.x + 10);
    expect(moved.y).toBeCloseTo(hole.y);
  });

  it('uses the legacy channel dimensions only for the Channel shape', () => {
    const at = { x: 14, y: 16 };
    expect(fingerHoleAt(at, 'stadium')).toMatchObject({ ...at, shape: 'stadium', width: 40, height: 12 });
    expect(fingerHoleAt(at, 'rectangle')).toMatchObject({ ...at, shape: 'rectangle', width: 12, height: 12 });
    expect(fingerHoleAt(at, 'circle')).toMatchObject({ ...at, shape: 'circle', width: null, height: null });
  });
});

describe('binBody with channels', () => {
  it('carries the channels into the save body', () => {
    const one = fingerHoleAt({ x: 42, y: 21 }, 'stadium');
    const body = binBody({ ...board(), channels: [one] });
    expect(body.channels).toEqual([one]);
  });
});

describe('channel drag helpers', () => {
  const grid = { x: 2, y: 2 };
  // 84x84 bin, inset 2.6; stadium 40x12 (half 20x6): keep-out x 22.6..61.4, y 8.6..75.4
  const ch = () => fingerHoleAt({ x: 42, y: 42 }, 'stadium');

  it('nudges a channel 0.5 mm, and 2 mm with Shift, clamped', () => {
    expect(nudgeChannel(ch(), 'ArrowRight', false, grid, 2.6).x).toBe(42.5);
    expect(nudgeChannel(ch(), 'ArrowRight', true, grid, 2.6).x).toBe(44);
    // clamped at the keep-out edge: hi_x = 61.4
    const atWall = { ...ch(), x: 61.4 };
    expect(nudgeChannel(atWall, 'ArrowRight', false, grid, 2.6).x).toBe(61.4);
    // ArrowUp moves y down (y-down frame, up is -)
    expect(nudgeChannel(ch(), 'ArrowUp', false, grid, 2.6).y).toBe(41.5);
  });

  it('snaps then clamps a dropped channel, clamp last', () => {
    // 43.2 snaps to 45 (inside the keep-out)
    expect(snapAndClampChannel({ ...ch(), x: 43.2 }, grid, 2.6, 5).x).toBe(45);
    // 63.2 snaps to 65, which is past hi_x 61.4: the clamp wins
    expect(snapAndClampChannel({ ...ch(), x: 63.2 }, grid, 2.6, 5).x).toBe(61.4);
    // Snap off (0) keeps the released value clamped
    expect(snapAndClampChannel({ ...ch(), x: 43.2 }, grid, 2.6, 0).x).toBe(43.2);
  });
});

describe('padding', () => {
  it('carries the padding into the stored body and sees a padding change', () => {
    const s = { ...board(), padding: 2.5 };
    expect(binBody(s).padding).toBe(2.5);
    expect(sameBoard(board(), s)).toBe(false);
  });
});

import { describe, expect, it } from 'vitest';
import type { Traced, TracedOutline } from './api';
import { filterTools, nextToolName, sizeLabel, toolCardMeta, traceSummary, whenLabel, trashLabel, cleanName, shouldRename, latestVersions, versionsOf } from './home';

const ring = (w: number, h: number, pts: number): TracedOutline => ({
  points: Array.from({ length: pts }, (_, i) => ({ x: (i % 2) * w, y: (i % 2) * h })),
  holes: [],
  origin_mm: [0, 0],
  width_mm: w,
  height_mm: h,
});

const traced = (outlines: TracedOutline[]): Traced => ({
  model: 'birefnet-v2',
  mm_per_px: 0.1,
  photo_mm: [210, 297],
  outlines,
  symmetrize: false,
});

describe('traceSummary', () => {
  it('names the largest outline, not the first', () => {
    const t = traced([ring(7.7, 7.7, 12), ring(56.8, 198.5, 166), ring(20, 20, 30)]);
    const s = traceSummary(t);
    expect(s.count).toBe(3);
    expect(s.widthMm).toBe(56.8);
    expect(s.heightMm).toBe(198.5);
    expect(s.points).toBe(166);
  });

  it('survives a trace with nothing found', () => {
    const s = traceSummary(traced([]));
    expect(s.count).toBe(0);
    expect(s.points).toBe(0);
  });
});

describe('sizeLabel and toolCardMeta', () => {
  it('prints the bounding box in millimetres', () => {
    expect(sizeLabel({ outline: [{ x: -20, y: -10 }, { x: 20, y: 10 }] })).toBe('40.0 × 20.0 mm');
    expect(sizeLabel({ outline: [] })).toBe('no outline');
  });

  it('joins the size, the point count and the thickness', () => {
    const tool = {
      outline: [{ x: -50, y: -11 }, { x: 50, y: 11 }],
      thickness_mm: 18,
    };
    expect(toolCardMeta(tool)).toBe('100.0 × 22.0 mm · 2 pts · 18 mm thick');
    expect(toolCardMeta({ ...tool, thickness_mm: null })).toContain('no thickness');
    expect(toolCardMeta({ outline: [], thickness_mm: null })).toBe('no outline · no thickness');
  });
});

describe('whenLabel', () => {
  const now = 1_000_000_000_000;
  it('reads like a relative time', () => {
    expect(whenLabel(now - 10_000, now)).toBe('just now');
    expect(whenLabel(now - 3 * 60_000, now)).toBe('3 min ago');
    expect(whenLabel(now - 5 * 3_600_000, now)).toBe('5 h ago');
    expect(whenLabel(now - 2 * 86_400_000, now)).toBe('2 d ago');
  });
});

describe('filterTools', () => {
  const tools = [{ name: 'Pliers' }, { name: 'Ceramic knife' }, { name: 'needle-nose PLIERS' }];
  it('filters by name, case-insensitively', () => {
    expect(filterTools(tools, 'pliers').map((t) => t.name)).toEqual(['Pliers', 'needle-nose PLIERS']);
    expect(filterTools(tools, '  knife ').map((t) => t.name)).toEqual(['Ceramic knife']);
    expect(filterTools(tools, '')).toHaveLength(3);
    expect(filterTools(tools, 'zzz')).toHaveLength(0);
  });
});

describe('nextToolName', () => {
  it('names the first free "tool N"', () => {
    expect(nextToolName([])).toBe('tool 1');
    expect(nextToolName([{ name: 'pliers' }])).toBe('tool 1');
    expect(nextToolName([{ name: 'tool 1' }, { name: 'pliers' }])).toBe('tool 2');
  });

  it('fills a gap left by a deleted tool and ignores case and padding', () => {
    expect(nextToolName([{ name: 'Tool 1' }, { name: ' tool 3 ' }])).toBe('tool 2');
  });
});

describe('trashLabel', () => {
  it('names the trash control, with its count only once there is something in it', () => {
    expect(trashLabel(0)).toBe('Trash');
    expect(trashLabel(1)).toBe('Trash (1)');
    expect(trashLabel(3)).toBe('Trash (3)');
  });
});

describe('cleanName', () => {
  it('trims a name draft and keeps inner spacing', () => {
    expect(cleanName('  tool 1  ')).toBe('tool 1');
    expect(cleanName('Bahco  2101')).toBe('Bahco  2101');
    expect(cleanName('   ')).toBe('');
    expect(cleanName('')).toBe('');
  });
});

describe('shouldRename', () => {
  it('is true only for a non-empty name that differs from the current one', () => {
    expect(shouldRename('tool 1', '  tool 2 ')).toBe(true);
    expect(shouldRename('tool 1', 'tool 1')).toBe(false);
    expect(shouldRename('tool 1', '  tool 1  ')).toBe(false);
    expect(shouldRename('tool 1', '   ')).toBe(false);
    expect(shouldRename('tool 1', '')).toBe(false);
  });
});

it('versions of a tool are listed once, by the newest', () => {
  const tools = [
    { id: 1, family: 1, version: 1 },
    { id: 2, family: 2, version: 1 },
    { id: 3, family: 1, version: 2 },
  ] as Parameters<typeof latestVersions>[0];
  expect(latestVersions(tools).map((t) => t.id)).toEqual([2, 3]);
  expect(versionsOf(tools, tools[2]).map((t) => t.id)).toEqual([1, 3]);
});


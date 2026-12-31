import { describe, expect, it } from 'vitest';
import { BIN_SHORTCUTS, matchBinShortcut } from './binShortcuts';

describe('bin shortcuts', () => {
  it('lists the plane keys in pill order', () => {
    expect(BIN_SHORTCUTS.map((r) => r.id)).toEqual([
      'select',
      'selectAll',
      'group',
      'ungroup',
      'reset',
      'remove',
      'channel',
      'snap',
      'shortcuts',
    ]);
  });

  it('every advertised key fires its own shortcut', () => {
    for (const row of BIN_SHORTCUTS) {
      const chord = row.chords[0];
      const event = {
        key: chord[chord.length - 1],
        ctrlKey: chord.includes('Ctrl'),
        shiftKey: chord.includes('Shift'),
      };
      expect(matchBinShortcut(event), row.id).toBe(row.id);
    }
  });

  it('reads V, C, G and ? whatever the case', () => {
    expect(matchBinShortcut({ key: 'V' })).toBe('select');
    expect(matchBinShortcut({ key: 'c' })).toBe('channel');
    expect(matchBinShortcut({ key: 'G' })).toBe('snap');
    expect(matchBinShortcut({ key: '?' })).toBe('shortcuts');
  });

  it('leaves other keys and modified keys alone', () => {
    expect(matchBinShortcut({ key: 'x' })).toBeNull();
    expect(matchBinShortcut({ key: 'z', ctrlKey: true })).toBeNull();
    expect(matchBinShortcut({ key: 'c', metaKey: true })).toBeNull();
    expect(matchBinShortcut({ key: 'g', altKey: true })).toBeNull();
  });

  it('reads the selection chords with Ctrl or Cmd', () => {
    expect(matchBinShortcut({ key: 'a', metaKey: true })).toBe('selectAll');
    expect(matchBinShortcut({ key: 'g', ctrlKey: true })).toBe('group');
    expect(matchBinShortcut({ key: 'G', ctrlKey: true, shiftKey: true })).toBe('ungroup');
  });

  it('gives every row a description', () => {
    for (const row of BIN_SHORTCUTS) {
      expect(row.label.length, row.id).toBeGreaterThan(0);
      expect(row.description.length, row.id).toBeGreaterThan(0);
    }
  });
});

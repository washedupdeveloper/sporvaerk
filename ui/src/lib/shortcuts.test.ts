import { describe, expect, it } from 'vitest';
import { POINT_SHORTCUTS, isTypingTarget, matchPointShortcut } from './shortcuts';

describe('matchPointShortcut', () => {
  it('maps the mode keys and the help key', () => {
    expect(matchPointShortcut({ key: 'v' })).toBe('edit');
    expect(matchPointShortcut({ key: 'V' })).toBe('edit');
    expect(matchPointShortcut({ key: 'a' })).toBe('edit');
    expect(matchPointShortcut({ key: 'x' })).toBe('remove');
    expect(matchPointShortcut({ key: 'Escape' })).toBe('leave');
    expect(matchPointShortcut({ key: '?' })).toBe('shortcuts');
    expect(matchPointShortcut({ key: '?', shiftKey: true })).toBe('shortcuts');
    expect(matchPointShortcut({ key: 'Delete' })).toBe('delete');
    expect(matchPointShortcut({ key: 'Backspace' })).toBe('delete');
  });

  it('maps undo and redo with Ctrl or Cmd', () => {
    expect(matchPointShortcut({ key: 'z', ctrlKey: true })).toBe('undo');
    expect(matchPointShortcut({ key: 'Z', ctrlKey: true, shiftKey: true })).toBe('redo');
    expect(matchPointShortcut({ key: 'y', ctrlKey: true })).toBe('redo');
    expect(matchPointShortcut({ key: 'z', metaKey: true })).toBe('undo');
    expect(matchPointShortcut({ key: 'a', ctrlKey: true })).toBe('all');
    expect(matchPointShortcut({ key: 'Z', metaKey: true, shiftKey: true })).toBe('redo');
  });

  it('ignores other chords and modified letters', () => {
    expect(matchPointShortcut({ key: 'v', ctrlKey: true })).toBe(null);
    expect(matchPointShortcut({ key: 'a', altKey: true })).toBe(null);
    expect(matchPointShortcut({ key: 'V', shiftKey: true })).toBe(null);
    expect(matchPointShortcut({ key: 'y', ctrlKey: true, shiftKey: true })).toBe(null);
    expect(matchPointShortcut({ key: 'q' })).toBe(null);
    expect(matchPointShortcut({ key: 'ArrowLeft' })).toBe(null);
  });
});

describe('POINT_SHORTCUTS', () => {
  it('has a chord and a label for every id the matcher can return', () => {
    const ids = POINT_SHORTCUTS.map((s) => s.id);
    expect(ids).toEqual([
      'edit',
      'remove',
      'delete',
      'all',
      'undo',
      'redo',
      'leave',
      'shortcuts',
    ]);
    for (const s of POINT_SHORTCUTS) {
      expect(s.chords.length).toBeGreaterThan(0);
      expect(s.chords[0].length).toBeGreaterThan(0);
      expect(s.label.length).toBeGreaterThan(0);
      expect(s.description.length).toBeGreaterThan(0);
    }
  });

  it('edit carries both V and A, and Esc names the edit mode it returns to', () => {
    const edit = POINT_SHORTCUTS.find((s) => s.id === 'edit');
    expect(edit?.chords).toEqual([['V'], ['A']]);
    const leave = POINT_SHORTCUTS.find((s) => s.id === 'leave');
    expect(leave?.label).toContain('Edit');
  });

  it('lists the two redo chords', () => {
    const redo = POINT_SHORTCUTS.find((s) => s.id === 'redo');
    expect(redo?.chords).toEqual([
      ['Ctrl', 'Shift', 'Z'],
      ['Ctrl', 'Y'],
    ]);
  });
});

describe('isTypingTarget', () => {
  it('is true for the controls a user types into and false elsewhere', () => {
    expect(isTypingTarget({ tagName: 'INPUT' } as unknown as EventTarget)).toBe(true);
    expect(isTypingTarget({ tagName: 'TEXTAREA' } as unknown as EventTarget)).toBe(true);
    expect(isTypingTarget({ tagName: 'SELECT' } as unknown as EventTarget)).toBe(true);
    expect(isTypingTarget({ tagName: 'DIV' } as unknown as EventTarget)).toBe(false);
    expect(isTypingTarget({ tagName: 'BUTTON' } as unknown as EventTarget)).toBe(false);
    expect(isTypingTarget(null)).toBe(false);
  });

  it('is true for a contenteditable element', () => {
    expect(
      isTypingTarget({ tagName: 'DIV', isContentEditable: true } as unknown as EventTarget),
    ).toBe(true);
  });
});

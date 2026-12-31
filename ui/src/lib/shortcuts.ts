// The trace step's point-editor keyboard shortcuts: one table drives the key handler, the
// toolbar hints and the ? overlay, so a hint cannot advertise a key that does nothing and a key
// cannot act without its hint. Mirrors the legacy editors' shortcut tables.
// No DOM here beyond a tag-name check, so vitest settles it in the node environment.

export type PointShortcutId =
  | 'edit'
  | 'remove'
  | 'delete'
  | 'all'
  | 'undo'
  | 'redo'
  | 'leave'
  | 'shortcuts';

export interface PointShortcutRow {
  id: PointShortcutId;
  /** alternative chords, each a list of display tokens: ['Ctrl', 'Z'] */
  chords: string[][];
  label: string;
  description: string;
}

export const POINT_SHORTCUTS: PointShortcutRow[] = [
  {
    id: 'edit',
    chords: [['V'], ['A']],
    label: 'Edit',
    description: 'Drag a point to move it; press the outline to add a point there',
  },
  {
    id: 'remove',
    chords: [['X']],
    label: 'Remove point',
    description: 'Click a point to remove it (an outline keeps at least three)',
  },
  {
    id: 'delete',
    chords: [['Del'], ['Backspace']],
    label: 'Delete points',
    description: 'Remove the selected points (an outline keeps at least three)',
  },
  {
    id: 'all',
    chords: [['Ctrl', 'A']],
    label: 'Select points',
    description: 'All of them. Ctrl+click adds one, Ctrl+drag boxes a group; then drag or turn them',
  },
  {
    id: 'undo',
    chords: [['Ctrl', 'Z']],
    label: 'Undo',
    description: 'Undo the last point edit',
  },
  {
    id: 'redo',
    chords: [
      ['Ctrl', 'Shift', 'Z'],
      ['Ctrl', 'Y'],
    ],
    label: 'Redo',
    description: 'Redo the last undone point edit',
  },
  {
    id: 'leave',
    chords: [['Esc']],
    label: 'Back to Edit',
    description: 'Clear the selection, or leave Remove mode',
  },
  {
    id: 'shortcuts',
    chords: [['?']],
    label: 'Keyboard shortcuts',
    description: 'Show or hide this list',
  },
];

export interface ShortcutEvent {
  key: string;
  ctrlKey?: boolean;
  metaKey?: boolean;
  shiftKey?: boolean;
  altKey?: boolean;
}

/** The point-editor shortcut a key event fires, or null. Ctrl and Cmd are the same modifier. */
export function matchPointShortcut(e: ShortcutEvent): PointShortcutId | null {
  if (e.altKey) return null;
  const mod = !!(e.ctrlKey || e.metaKey);
  const k = e.key;
  if (mod) {
    if (k.toLowerCase() === 'a' && !e.shiftKey) return 'all';
    if (k.toLowerCase() === 'z') return e.shiftKey ? 'redo' : 'undo';
    if (k.toLowerCase() === 'y' && !e.shiftKey) return 'redo';
    return null;
  }
  // '?' is Shift+/ on a keyboard, so it is matched before the Shift guard
  if (k === '?') return 'shortcuts';
  if (e.shiftKey) return null;
  if (k === 'Escape') return 'leave';
  if (k === 'Delete' || k === 'Backspace') return 'delete';
  switch (k.toLowerCase()) {
    case 'v':
    case 'a':
      return 'edit';
    case 'x':
      return 'remove';
    default:
      return null;
  }
}

/** true while focus is in a text field: shortcuts must not swallow what is being typed */
export function isTypingTarget(target: EventTarget | null): boolean {
  const el = target as HTMLElement | null;
  if (!el || typeof el.tagName !== 'string') return false;
  return (
    el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.tagName === 'SELECT' || el.isContentEditable === true
  );
}

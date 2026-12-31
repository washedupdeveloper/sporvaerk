// The layout plane's keyboard shortcuts: one table drives the key handler, the pill's hints
// and the ? overlay, so a hint cannot advertise a key that does nothing and a key cannot act
// without its hint (as the point editor's table does). No DOM here, so vitest settles it.

export type BinShortcutId =
  | 'select'
  | 'selectAll'
  | 'group'
  | 'ungroup'
  | 'reset'
  | 'remove'
  | 'channel'
  | 'snap'
  | 'shortcuts';

export interface BinShortcutRow {
  id: BinShortcutId;
  /** alternative chords, each a list of display tokens: ['Ctrl', 'Z'] */
  chords: string[][];
  label: string;
  description: string;
}

export const BIN_SHORTCUTS: BinShortcutRow[] = [
  {
    id: 'select',
    chords: [['V']],
    label: 'Select',
    description: 'Drag an item (Alt: no snapping); Shift picks several; Esc clears; V closes the notch picker',
  },
  {
    id: 'selectAll',
    chords: [['Ctrl', 'A']],
    label: 'Select all',
    description: 'Pick every tool, notch and label',
  },
  {
    id: 'group',
    chords: [['Ctrl', 'G']],
    label: 'Group',
    description: 'Keep the picked items together',
  },
  {
    id: 'ungroup',
    chords: [['Ctrl', 'Shift', 'G']],
    label: 'Ungroup',
    description: 'Split the picked groups',
  },
  {
    id: 'reset',
    chords: [['R']],
    label: 'Reset position',
    description: 'Put the picked items back where they were before their last move',
  },
  {
    id: 'remove',
    chords: [['Delete']],
    label: 'Remove',
    description: 'Take the picked items off the bin (Backspace too)',
  },
  {
    id: 'channel',
    chords: [['C']],
    label: 'Add Notch',
    description: 'Choose a notch shape to add at the bin centre',
  },
  {
    id: 'snap',
    chords: [['G']],
    label: 'Snap',
    description: 'Turn snap off, or back to the last step it held',
  },
  {
    id: 'shortcuts',
    chords: [['?']],
    label: 'Keyboard shortcuts',
    description: 'Show or hide this list',
  },
];

export interface BinKeyEvent {
  key: string;
  ctrlKey?: boolean;
  metaKey?: boolean;
  altKey?: boolean;
  shiftKey?: boolean;
}

/** The plane shortcut a key event fires, or null. Ctrl, Cmd and Alt are modifiers, not keys. */
export function matchBinShortcut(e: BinKeyEvent): BinShortcutId | null {
  if (e.altKey) return null;
  const k = e.key.toLowerCase();
  if (e.ctrlKey || e.metaKey) {
    if (k === 'a') return 'selectAll';
    if (k === 'g') return e.shiftKey ? 'ungroup' : 'group';
    return null;
  }
  if (e.key === '?') return 'shortcuts';
  if (k === 'delete' || k === 'backspace') return 'remove';
  if (k === 'r') return 'reset';
  if (k === 'v') return 'select';
  if (k === 'c') return 'channel';
  if (k === 'g') return 'snap';
  return null;
}

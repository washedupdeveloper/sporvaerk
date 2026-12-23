# Proposal — m49-tool-editor-shortcuts

## Why

The bin editor got its keyboard shortcuts and visible key hints in M48. The tool editor —
the other half of the flow, and the editor with the most modes (Select, Add point, Remove
point, Pill / Rounded square / Sphere cutouts, Finger notch, Fill in) — is still mouse-only,
and its Ctrl+Z / Ctrl+Shift+Z listener (`hooks/useHistory.ts`, shared with the polygon
editor) has no text-field guard: pressing Ctrl+Z inside a Size field undoes the outline as
well as the text. Undo and redo are also only on Ctrl+Shift+Z, while many users type Ctrl+Y.

## What Changes

- `frontend/src/lib/shortcuts.ts`: a second table `TOOL_SHORTCUTS` + `matchToolShortcut`
  (V select, A add point, X remove point, P pill, Q rounded square, O sphere, N finger
  notch, F fill in, R / Shift+R rotate the outline ±90°, G snap, Delete/Backspace delete the
  selected cutout, Esc deselect, `?` list; Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y listed for
  `useHistory`). `shortcutLabel` reads both tables. The bin table's Redo entry now lists
  Ctrl+Y too.
- `frontend/src/hooks/useHistory.ts`: the global Ctrl+Z handler gains the `isTypingTarget`
  guard and answers Ctrl/Cmd+Y for redo (the bin page's own listener gets the same alias).
- `frontend/src/components/Kbd.tsx` (new): the kbd chip, shared by both toolbars.
- `frontend/src/components/ShortcutsDialog.tsx`: takes a shortcuts table (defaults to the
  bin list) and derives the groups from it.
- `frontend/src/components/ToolEditor.tsx`: the same listener pattern as `BinEditor` —
  one table, same handlers as the buttons, ignored while typing in a field; renders the `?`
  dialog with the tool table.
- `frontend/src/components/ToolEditorToolbar.tsx`: kbd chips, `aria-keyshortcuts`,
  `aria-pressed` on the mode buttons, title hints (` · V` etc.), a Keyboard button.

## Capabilities

- **Added**: `specs/tracefinity/spec.md` — "The tool editor has keyboard shortcuts, shown
  on its buttons"; "History keys answer Ctrl+Y and ignore text fields".

## Impact

- Frontend only. The tool editor's existing undo/redo button titles are kept (their
  accessible names are asserted by `ToolEditor.test.tsx`), with aria-labels added so the
  new title suffix cannot change what the tests query.

## Out of scope

- Arrow-key nudge of the selected tool; flip / auto-rotate keys (flip is a two-axis pair
  with no natural single key).
- Redo in any other surface with its own history.

# Proposal — m48-keyboard-shortcuts

## Why

Every bin-editor action is a toolbar click or a drag. Nothing is reachable from the
keyboard: not deleting the selected tool or cutout (you must select it, then find the trash
button), not switching to the text tool (or back to Select), not nudging the selected
tool's rotation, not seeing what keys exist at all. A user coming from Excalidraw or Figma
expects V/T for the tools, Delete/Backspace for the selection, R for a quarter turn, and a
`?` list of everything bindable — with the key shown on the button that does the same thing.

## What Changes

- `frontend/src/lib/shortcuts.ts` (new): `BIN_SHORTCUTS` — the one table of the bin
  editor's chords (label, description, group, owner), `matchShortcut(event)` returning a
  `BinShortcutId`, `shortcutLabel(id)` for the kbd chip and `isTypingTarget` so a key typed
  into a field is never a shortcut.
- `frontend/src/components/ShortcutsDialog.tsx` (new): the `?` dialog — every shortcut, by
  group (Tools / Edit / View), with kbd chips per chord alternative.
- `frontend/src/components/BinEditor.tsx`: a window `keydown` listener that resolves the
  chord through `matchShortcut` and runs the *same* handler its toolbar button runs. Keys:
  V select, T text, C channel, G snap, Delete/Backspace delete the selection, R / Shift+R
  rotate ±90° (tool, cutout or label), Ctrl/Cmd+D duplicate the selected tool via the page's
  duplicate handler (new `onDuplicateTool` prop), Esc deselect, `?` the shortcut list.
  Ctrl+Z / Ctrl+Shift+Z stay with the page's history listener.
- `frontend/src/components/BinEditorToolbar.tsx`: each shortcut-bearing button shows its
  key as a kbd chip, carries `aria-keyshortcuts`, and its title ends with `· <key>`; a
  `Keyboard` button (aria-label "Keyboard shortcuts") opens the dialog.
- `frontend/src/app/bins/[id]/page.tsx`: pass `onDuplicateTool={handleDuplicateTool}`.
- tests: `lib/shortcuts.test.ts` (7: matcher per key group, unknown/Alt ignored, every
  entry labelled, typing-target check); `BinEditor.shortcuts.test.tsx` (11: T/V tool switch,
  Backspace deletes only the selected cutout, Delete the selected tool, Esc deselects,
  R/Shift+R turns, Ctrl+D duplicate, G snap toggle, `?` open / Esc close, C channel, the
  button kbd chips, typed keys
  ignored).

## Capabilities

- **Added**: `specs/tracefinity/spec.md` — "The bin editor has keyboard shortcuts, shown on
  its buttons".

## Impact

- Frontend only; no API, schema or STL change.
- The Snap button's title gains ` · G` (one existing test updated accordingly).
- The `?` list and the tooltips are the discoverability surface; no action is reachable
  only by key.

## Out of scope

- The tool editor (cutout draw modes) keeps its click-only controls; a later change can
  add its own table.
- Arrow-key nudge of the selected tool (a geometry action with padding limits of its own).

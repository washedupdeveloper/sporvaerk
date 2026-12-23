# Design — m49-tool-editor-shortcuts

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | A second table (`TOOL_SHORTCUTS` / `matchToolShortcut`) beside the bin one, same shape (`ShortcutRow<Id>`), one `shortcutLabel` reading both; the dialog takes a `shortcuts` prop and derives its groups from the table order. | One union table with a per-editor flag (the two editors bind the same letter differently in places and the dialog would need filtering anyway); a copy of the dialog for the tool editor. | `lib/shortcuts.test.ts` maps every tool key; `ToolEditor.shortcuts.test.tsx` presses the keys the dialog lists. |
| D2 | Each key runs the button's handler — `setEditMode`, `addFingerNotch`, `rotateAll`, `handleDeleteHole` — and refuses where the button is disabled (`previewSmoothed` for add/remove point, `<= 3` points for remove, no rings for fill in, no selected cutout for delete). | Entering a disabled mode by key (the canvas would accept clicks the toolbar says are unavailable). | `ToolEditor.shortcuts.test.tsx` with 4-point & 3-point outlines (a 3-point outline leaves Remove unpressed). |
| D3 | Ctrl+Z is **not** matched by the editor's table (`matchToolShortcut` returns null for any Ctrl/Cmd combo); `useHistory` owns it and gains the `isTypingTarget` guard and the Ctrl+Y alias, and the bin page's listener answers Ctrl+Y too. | A second Ctrl+Z listener in the editor (two undos per press); a text-field guard only in one place (the bug this fixes is in the shared hook). | `hooks/__tests__/useHistory.test.ts`: Ctrl+Y redoes; Ctrl+Z in an input leaves `onChange` uncalled. `matchToolShortcut({key:'z', ctrlKey:true})` is null. |
| D4 | The undo/redo buttons keep their title text as the accessible name (`aria-label="Undo (Ctrl+Z)"`) so existing tests still find them; the redo title mentions both chords. | Renaming the titles and rewriting the 4 existing test queries. | `ToolEditor.test.tsx` 46 tests unchanged and passing. |

## Evidence

- `pnpm exec vitest run` (scratch tree): 73 files / 645 tests passed (was 72 / 630).
- Red proof: with the sources reverted, 15 of the new/extended tests fail (9 ToolEditor
  shortcuts, 4 matcher, 2 useHistory); the pre-existing ones pass.
- `npx tsc --noEmit`: rc=0.
- Patch chain: 32 patches applied in order to upstream 0.12.0, `diff -rq` vs `/tmp/tf-work` clean.

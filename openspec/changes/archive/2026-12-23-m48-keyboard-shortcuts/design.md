# Design — m48-keyboard-shortcuts

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | One table (`lib/shortcuts.ts`): the key handler, the kbd chip on each toolbar button and the `?` dialog all read `BIN_SHORTCUTS`, so a hint cannot advertise a key that does nothing and a key cannot act without its hint. | A `switch (e.key)` inside the component plus hand-typed tooltips (two lists that drift: the classic "hint says R, R does nothing" bug). | `lib/shortcuts.test.ts` labels every entry; `BinEditor.shortcuts.test.tsx` presses the keys the dialog lists and sees the buttons' `aria-pressed` change. |
| D2 | A shortcut calls the **same handler** as its button — `handleDeleteTool`/`handleDeleteLabel`/`handleDeleteHole`, `handleRotateToolBy`, `handleAddChannel`, the page's `handleDuplicateTool` via `onDuplicateTool` — never a parallel implementation. | New key-only code paths (undo, save, regenerate and padding would silently diverge between the button and the key). | `BinEditor.shortcuts.test.tsx`: Backspace on a cutout calls `onPlacedToolsChange` with only that cutout missing (same shape the "Remove cutout" test asserts); Ctrl+D goes through `onDuplicateTool`. |
| D3 | Chords that belong to another owner stay with it: Ctrl+Z / Ctrl+Shift+Z are listed in the dialog but matched by the page's history listener (`owner: 'page'`), so the editor's listener returns null for them. | Another Ctrl+Z listener in the editor (two undos per press). | `matchShortcut({key:'z', ctrlKey:true})` is null (`lib/shortcuts.test.ts`); the page's existing undo test still passes. |
| D4 | The listener reads a ref reassigned every render; the window listener is registered once. | Re-subscribing the listener on every state change (deps array with `selection`, `placedTools`, … — easy to miss one and get a stale closure). | Every editor test presses a key after a selection change (mouseDown/mouseUp) and the handler sees the new selection. |
| D5 | A key typed into an input/textarea/select/contentEditable is not a shortcut (`isTypingTarget`); buttons are not typing targets. | Matching globally and hoping no field uses V/T/Backspace (typing "vt" in a label field switches tools and deletes the selection). | `BinEditor.shortcuts.test.tsx` "a key typed into a field is not a shortcut"; `shortcuts.test.ts` checks inputs/textarea/select true, button/div false. |

## Evidence

- `pnpm exec vitest run` (scratch tree): 72 files / 630 tests passed (was 70 / 612).
- Red proof: `BinEditor.shortcuts.test.tsx` 9/11 fail on the unpatched editor (the 2 hint / channel tests need the same patch); `lib/shortcuts.test.ts` passes (pure table).
- `npx tsc --noEmit`: rc=0.
- Patch chain: 31 patches applied in order to upstream 0.12.0, `diff -rq` vs `/tmp/tf-work` clean.

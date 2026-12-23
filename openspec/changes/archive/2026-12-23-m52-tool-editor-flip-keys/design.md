# Design — m52-tool-editor-flip-keys

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | Flip keys reuse the Shift layer (`Shift+H`, `Shift+V`) and auto-orient takes `Shift+A`; `Shift+R` stays rotate-ccw. The Shift branch in `matchToolShortcut` switches on the letter, the unshifted table is untouched. | Unshifted letters (h/v/a collide with mode keys: `v` select, `a` add point); a separate chord parser (one table rule already exists). | `shortcuts.test.ts`: the three new keys map, `Shift+R` still `rotate-ccw`, `Shift+X` is null. |
| D2 | Each key calls the button's handler (`flipAll`, `handleAutoRotateWrapped`); auto-orient returns `false` when there is no `onAutoRotate` or one is running, so the event is not swallowed. | A key-only flip path (would skip the photo mirror in `flipAll`). | `ToolEditor.shortcuts.test.tsx`: points flip (asymmetric outline), `onAutoRotate` called once, no handler → no change. |
| D3 | The flip/auto buttons keep their accessible names by adding `aria-label` and moving the key into `title` (`Flip horizontally · Shift+H`). | Rewriting the title alone and the existing `getByRole(name: 'Flip horizontally')` test. | `ToolEditor.test.tsx` `keeps %s when changing detail` unchanged and passing. |
| D4 | The cutout menu lists the finger notch (same handler as the toolbar button) and a one-line note; the preset is a shared `CutoutParamFields` button shown for stadium cutouts using the finger-slot constants. | A separate preset module per editor (the field panel is already shared). | `ToolEditor.test.tsx` menu test; `BinEditor.cutoutParams.test.tsx` preset sets width 40, height 24, radius 20. |

## Evidence

- `pnpm exec vitest run` (scratch tree): 75 files / 670 tests passed (was 75 / 663).
- Red proof: 7 new tests fail on the reverted sources (`lib/shortcuts.ts`, `ToolEditor.tsx`,
  `ToolEditorToolbar.tsx`, `CutoutParamFields.tsx`).
- `npx tsc --noEmit`: rc=0.
- Patch chain: 35 patches applied in order to upstream 0.12.0, `diff -rq` vs `/tmp/tf-work` clean.

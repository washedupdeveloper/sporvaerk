# Design — m44-cutout-click-keeps-selection

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | Swallow exactly one canvas `click` after a pointer gesture ends: `handleMouseUp` sets `gestureClickRef`, `handleBackgroundClick` consumes the flag and returns, any `mousedown` (capture) clears the flag. | Removing `setSelection(null)` from `handleBackgroundClick` (loses click-empty-space-to-deselect); moving the deselect to `mousedown` only (a press on the background must still deselect, but a press on a cutout followed by a release outside must not — the gesture that just selected must survive); making `handleHoleMouseDown` call `e.preventDefault()` (does not stop the click on the common ancestor). | `BinEditor.cutoutClick.test.tsx`: without the fix 4 of 4 tests fail (0 grips after the trailing click); with it 4 of 4 pass, and a probe on an unpatched tree shows a plain click on a bin-level channel leaves 0 grips. |
| D2 | The flag is armed by `mousedown` on `window` in the capture phase, not by the drag's own `useEffect` — so a press-and-release with no movement (a plain click on a cutout) is covered too; the drag effect only runs while `dragging` is set, and for a press with no move it is torn down on `mouseup` before the browser's click. | Arming in the drag effect only (misses a press with no move — exactly the reported "click them" case). | The press-and-release test: `mouseDown`, `mouseUp`, `click` — no `mouseMove` at all; it fails without the capture-phase arming. |

## Evidence

- `nix shell nixpkgs#nodejs_24 nixpkgs#pnpm_10 -c pnpm exec vitest run` in the scratch copy of
  the patched frontend: 67 files / 587 tests passed (unfiltered run), of which
  `BinEditor.cutoutClick.test.tsx` is 4 tests.
- Red proof, same file, unpatched `BinEditor.tsx`: 4 tests failed.
- Probe, unpatched tree: a bin-level channel clicked once (`mousedown`, `mouseup`, `click`)
  leaves 0 resize grips; with the fix, 4.
- Tool editor probe (same event order): its cutout stays selected — unaffected.

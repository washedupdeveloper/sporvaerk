# Design — m51-arrow-nudge

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | One translation rule in `lib/nudge.ts::clampNudge`: valid starts go through `clampBodyTranslation` (bisection, stops at the first wall/padding limit); an invalid start is treated as the drag does — a cutout (wallIsHardLimit) is pulled back by `clampDeltaToWall`, a tool moves freely. The tool-drag and cutout-drag branches in `BinEditor.handleMouseMove` now call the same function. | Copying the drag's clamp into the new key handler (two implementations of "where a translation stops"); re-deriving a simpler clamp for nudge (would disagree with the drag at a padding gap). | `lib/nudge.test.ts` covers full step, wall keep-out, padding gap, invalid-start tool free, cutout pulled back. `BinEditor.cutoutHandles`/`holeDrag` tests unchanged after the drag refactor. |
| D2 | The bisection stops *just short* of the limit (10 iterations: 1.4 mm → 1.3965, 119.4 → 119.3965). Accepted as the drag's existing behaviour rather than adding an exact-limit step. | An exact clamp when the limit is the wall (a different arithmetic for the key path than the drag). | `nudge.test.ts` and `BinEditor.nudge.test.tsx` assert `<= limit` and `toBeCloseTo(limit, 2)`. |
| D3 | Nudges go through `onPlacedToolsChange`/`onChannelsChange`/`onTextLabelsChange` — the same handlers as drags — so the page's history records one undo step per nudge, save and STL regenerate follow. | Mutating local state and saving once at key-up (undo would skip every intermediate position). | `BinEditor.nudge.test.tsx` reads the handler call; the page's `binHistory.commit` per change is existing behaviour. |
| D4 | Step is exactly 1 mm, 10 mm with Shift, not snapped to the grid even when Snap is on; preventDefault only when a selection took the key. | Snapping the nudge through `snapToGrid` (a 1 mm step would jump 5 mm); always preventing default (the page could not scroll with the editor focused). | "with nothing selected the arrows do nothing" — handlers uncalled; a valid arrow press moves exactly 1 mm. |

## Evidence

- `pnpm exec vitest run` (scratch tree): 75 files / 663 tests passed (was 73 / 647).
- Red proof (reverted `BinEditor.tsx` + `lib/shortcuts.ts`): 9 of the 27 new/extended tests
  fail (all 6 behavioural nudge tests, 3 matcher/table tests); `lib/nudge.test.ts` passes
  (pure new module).
- `npx tsc --noEmit`: rc=0.
- Patch chain: 34 patches applied in order to upstream 0.12.0, `diff -rq` vs `/tmp/tf-work` clean.

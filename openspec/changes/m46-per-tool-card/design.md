# Design — m46-per-tool-card

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The duplicate's position comes from a pure helper `lib/placedTools.ts::duplicatePlacedTool`, scanning the four directions (right, below, left, above) in 1 mm steps for the first position where `bodyPlacementIsValid` (outline + its cutouts) holds against every placed tool and the wall keep-out. | Placing the copy at the bin centre (stacks on top of the source, pockets merge); a fixed +gap offset (may cross the wall or another tool); let the user drag it out (no feedback that anything was duplicated). | `lib/placedTools.test.ts`: 40 mm tool, gap 5 -> copy at 55..95; flush-right tool -> copy left of the source; blocker in the way -> copy below, still valid; `placementIsValid` asserts the gap and the wall margin in every case. |
| D2 | Delete and Duplicate go through the page's `handlePlacedToolsChange`, the same handler the canvas uses. | Calling `setPlacedTools` directly (undo/redo would miss the step and the history push would not record it). | `page.test.tsx`: after Duplicate the saved `placed_tools` has two entries with distinct ids; after Delete one entry, the other tool's id. |
| D3 | The card's depth field uses `resolvePocketDepth` with `defaultLabel`, so a measured tool reads `Measured 9.5 mm` on the card the same as in the toolbar. | Leaving the card on the plain bin default (wrong text: a measured tool read `Default` there). | `PlacedToolsCard.test.tsx`: a tool with `thickness_mm: 9.5` shows `Measured 9.5 mm` and no `Default`. |

## Evidence

- `nix shell nixpkgs#nodejs_24 nixpkgs#pnpm_10 -c pnpm exec vitest run` (scratch tree):
  69 files / 602 tests passed (was 68 / 592).
- `tsc --noEmit`: rc=0 (vitest strips types; the Next build typechecks).
- Patch chain: 29 patches applied in order to upstream 0.12.0, `diff -rq` vs `/tmp/tf-work`
  clean.

# Design — m47-cutout-params-bin

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The parameter fields move out of `ToolEditor.tsx` into `components/CutoutParamFields.tsx`; both editors render it (one implementation per rule — AGENTS.md's Core modules rule). `ToolEditor` passes its existing `editHole`; the bin editor passes `updateSelectedHole`. | Copying the ~80 lines of fields into `BinEditor.tsx` (two copies to keep in step); leaving the tool editor alone and only adding the bin panel (a duplicate). | `ToolEditor.test.tsx` 46 tests still pass after the swap; `tsc --noEmit` rc=0; the patch deletes 118 lines from `ToolEditor.tsx` for the 126-line shared component. |
| D2 | The bin editor's typed edit reuses `fitCutoutWithin` — the same growth-limit bisection the resize drag used — and the drag's inline `lerp` block is replaced by it. One rule for "where a cutout stops growing". | Keeping the drag's inline bisection and adding a second clamp in the typed path (two copies of the same 20 lines). | `BinEditor.cutoutHandles.test.tsx` 4 tests unchanged (the drag clamp still stops the grow at the wall: 46.8 for a pill at x = 30, 178.8 for x = 87); `BinEditor.cutoutParams.test.tsx` "stops a typed length at the wall keep-out" asserts the same limit. |
| D3 | A typed size keeps the cutout's **centre** (the corner grips pin the opposite corner and move the centre). | Keeping the corner pin in the typed path (a typed length would drift the cutout). | The centre test: 44 x 26 at (63, 42) -> 52 x 26 at (63, 42), x/y asserted unchanged. |

## Evidence

- `nix shell nixpkgs#nodejs_24 nixpkgs#pnpm_10 -c pnpm exec vitest run` (scratch tree):
  70 files / 612 tests passed (was 69 / 602).
- Red proof: `BinEditor.cutoutParams.test.tsx` 3/3 fail on the unpatched `BinEditor.tsx`.
- `npx tsc --noEmit`: rc=0 — it caught one real type error (`corner_radius` is `number | null`)
  that vitest, which strips types, did not.
- Patch chain: 30 patches applied in order to upstream 0.12.0, `diff -rq` vs `/tmp/tf-work`
  clean.

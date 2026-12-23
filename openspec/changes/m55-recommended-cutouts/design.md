# Design — m55-recommended-cutouts

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | One table `RECOMMENDED_CUTOUTS` whose sizes are composed from the `lib/cutouts` constants (plus `SPHERE_RADIUS_MM`/`ROUNDED_SQUARE_MM` added there) so the advice and what a click places cannot drift. | Literal sizes in the UI (drift the moment a constant changes); a `recommended` flag on each toolbar button (no single place to read the basis). | `recommendedCutouts.test.ts`: sizes equal the constants and the literals 40 × 24 / 44 × 26; `recommendedPatch('sphere')` is `{ radius: 15 }`. |
| D2 | Two size families are hand-sized (pill/notch/channel: "a bare hand or a work glove"), the sphere is "a fingertip", the rounded square is explicitly "no hand in particular". | Claiming every default is anthropometric (the 20 mm square and the 30 mm dish were never sized from a hand table). | `recommendedCutouts.test.ts` asserts the three `fits` strings. |
| D3 | The first-run coach renders in `ToolEditor` when `fingerHoles.length === 0`; a `?` tooltip carries the basis; **Add** drops the notch via `addFingerNotch` (the same handler as the N key) and both buttons write `sporvaerk:cutout-coach-dismissed`; the effect reads localStorage after mount (no SSR mismatch). | A modal tour step (blocks the canvas, no context); coach on every tool (noise once you know). | `CutoutCoach.test.tsx` (4) and `ToolEditor.coach.test.tsx` (4): shows with no cutout, gone with one, adds a 44 × 26 stadium, stays dismissed. |
| D4 | The panel's recommended block is derived from the cutout's shape, with an optional `recommended` prop so the bin editor tells a channel apart from a pill. | Keeping the stadium-only "Printable notch" button. | `BinEditor.cutoutParams.test.tsx`: pill shows `Use recommended · 40 × 24 mm` + "Fits a bare hand or a work glove"; a sphere shows `Use recommended · 30 mm` and resets radius to 15. |

## Evidence

- `pnpm exec vitest run` (scratch tree): 79 files / 696 tests passed (was 77 / 682).
- Red proof: with the sources reverted and the two new modules removed, 5 test files fail
  (4 assertions + missing modules) and 48 pass.
- `npx tsc --noEmit`: rc=0.
- Patch chain: 38 patches applied in order to upstream 0.12.0, `diff -rq` vs `/tmp/tf-work` clean.

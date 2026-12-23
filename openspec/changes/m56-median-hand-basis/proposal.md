# Proposal — m56-median-hand-basis

## Why

M55's `?` explanations named the 95th-percentile finger as the basis of the sizes. The
owner wants the UI to say what the sizes are based on in the terms a user recognises — the
**median adult hand** — with no named bare-hand / glove presets.

## What Changes

- `lib/recommendedCutouts.ts`: the `basis` of the pill, pinch notch, channel and sphere
  starts from the median adult hand (50th percentile: index 15.2 mm, middle 15.4 mm, thumb
  16.4 mm wide; J. Eng. Design & Technology, Vol. 19 No. 2, 2019) and still states that a
  95th-percentile finger with a glove clears. The rounded square keeps "no hand rule".
- `lib/cutouts.ts`: the constants' provenance comments lead with the median.
- `docs/usage-tracefinity.md`: the recommended-sizes table and the two older paragraphs
  quote the median column; the stale "Printable notch" label is corrected to "Use
  recommended".
- `DECISIONS.md`: a new row beside the M19 row — the basis shown is the median adult hand.
- tests: `recommendedCutouts.test.ts` asserts the median figures and the 50th-percentile
  wording (and the 95th-percentile note); `CutoutCoach.test.tsx` tooltip names the median
  thumb.

## Impact

- Copy only; no geometry, no size changes. Sizes stay 40 × 24, 44 × 26, 60 × 26, 30, 20 × 20.

## Out of scope

- Named bare-hand / glove presets (declined by the owner).

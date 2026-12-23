# Design — m56-median-hand-basis

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | Quote the 50th-percentile (median) widths from the same hand table M19 used: index 15.16, middle 15.36, thumb 16.41 mm; the pill explains 15.4 + ~4 mm glove ≈ 19.5 mm → 24 mm leaves ~4 mm, and notes the 95th percentile (18.3 + glove = 22.3) still clears. | Rewriting the M19 decision (history, not a wording fix); keeping 95th percentile as the headline (the 95th-percentile finger is not what a user calls their hand). | `recommendedCutouts.test.ts`: `pill.basis` contains `median adult hand`, `15.2 mm`, `50th percentile`, `95th-percentile`. |
| D2 | The notch basis is the median thumb + index pair (16.4 + 15.2 = 31.6 mm, 44 mm with clearance) replacing the unclear "18 + 24 mm = 42 mm". | Keeping the old sum (its second term was never documented). | `pinchNotch.basis` contains `16.4 mm`; the coach tooltip shows the pinch basis. |
| D3 | The sphere basis names the median finger (~15 mm) against the ~28–30 mm opening; the rounded square keeps "Not sized to a hand". | Inventing a hand rule for the square. | `sphere.basis` contains `median adult finger`; `roundedSquare.fits` contains `no hand`. |

## Evidence

- `pnpm exec vitest run` (scratch tree): 79 files / 696 tests passed; `tsc --noEmit` rc=0.
- Red proof: the 2 wording tests fail on the M55 text (`median adult hand` / `median adult thumb` absent).
- Patch chain: 39 patches applied in order to upstream 0.12.0, `diff -rq` vs `/tmp/tf-work` clean.

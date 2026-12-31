# fixes-port: bring the fit, cut and trace fixes from `fixes`

## Why
The `fixes` branch left this line before r50. These nine of its fixes are still missing here.

## What Changes
- Bevels stay inside the interior; end depth bands reach the pocket ends.
- The 3D view refits when the model size changes.
- A white background is not a sheet, and the scale step says so.
- The one-tool fit counts the clearance.
- Too-low bins, oversized grids and bad sizes answer 409; a chamfer must be a number.
- A traced outline is reduced to evenly spaced vertices.

## Non-goals
The `fixes` workflow redesign, and rebuilding the bin when a setting changes.

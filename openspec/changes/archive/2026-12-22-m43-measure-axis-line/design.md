# Design — m43-measure-axis-line

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The tip and back are the two points where the tool's long axis (the long side of the rim's minimum-area bounding rectangle) meets the tool's centre line across the axis: u = the axis extremes, v = the middle of the rim's v extent. One straight line from back to tip, span = the tool's length. | Keeping M42's band mean (put the two ends on heights 119.8 px apart on the user's own photo — the measured span ran diagonally); the axis extremes of the bounding rectangle (same thing, but the centre line is what makes the line flush with the tool's symmetry); a single rim pixel at each end (jagged, and it picks one jaw or handle arbitrarily). | `toolExtremes` test: a 100 x 40 rim with 60 px tall handle end and 10 px jaw end gives both ends y = 30 and x 0 / 100. Real-photo probe: work image 1400 x 973, axis 0 deg, u 47..1353, v 46..926, vMid 486 → tip (1353, 486), back (47, 486), offset 0 px (was 119.8). |
| D2 | The editor draws the axis as one straight dashed guide between the two ends plus crosshair markers; the dotted rim is removed (it read as scattered dots), though the rim is still a snap target. | Keeping the dotted rim and adding the line (more clutter; the user said the dots are not what they imagined); a solid line (looks like the measured span itself — the measured span is drawn separately as a yellow dashed line between the handles). | `ReferenceScaleEditor.test.tsx`: `tool-axis` exists and its endpoints are (100, 20) and (100, 180) on the test ring; no `tool-outline` element is in the DOM. |

## Evidence

- `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link`: 35 files / 272 passed.
- Real-photo probe (`/tmp/m43_probe/probe_alpha_photo.py`, the user's uploaded PNG with its
  alpha): old ends 119.8 px apart vertically, new ends 0 px apart.

# Design — m42-measure-shift-and-tool-ends

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The tool's tip and back are the ends of the long axis of the rim's minimum-area bounding rectangle: the mean of the rim points within 2 % of the axis (at least 1 px) at each end, with the extreme coordinate kept exactly so the span equals the tool's length. The axis points right (down when vertical) and the tip is its far end. | Pure min/max along x or y (a diagonal tool's span is wrong by cos); one single extreme point (for two jaw tips it picks one arbitrary eye, not the centre between them); a pure projection to the extreme (the span would shrink by the width of the tool's end face). | `toolExtremes` tests: the 100 x 40 px rim gives a 100 px span, both ends on the centre line y = 50, tip at x = 100; a 100 x 10 bar at 30 deg gives the end-face centres (100 u + 5 v and 5 v); fewer than 3 points gives null. |
| D2 | Shift constrains the *drag vector* from the other handle to the nearest multiple of 45 degrees and takes the projection onto that ray. | Snapping only the angle and reusing the raw radius (a drawing app keeps the projection length; the raw radius moves the point off the ray); rotating the tool (the measure pair is a pair of points, there is nothing to rotate). | `constrainAngle` tests: (100, 6) from the anchor lands on the horizontal ray at length 100; (100, 93) lands on the 45 degree ray at length (100 + 93) / sqrt 2; (6, 100) lands on the vertical ray; a pointer on the anchor stays there. The editor test: a drag to (100, 102) with shiftKey lands at (100, 100). |
| D3 | Precedence while dragging, as in CAD: a tip/back within 24 screen px wins, then Shift, then a rim point within 14 px, then the pointer. Shift pressed or released mid-drag re-evaluates the last pointer position. The tip and back are drawn as markers so the targets are visible. | Shift taking precedence over the object snap (the user asked for tip/back alignment explicitly and CAD object snap beats ortho); snap radius in image px (its on-screen feel would change with zoom). | The editor test: a drop 5.7 px from the tip at (100, 180) lands on the tip at the 24 px reach, not on the rim; a drop 2 px from the rim (160, 100) with no Shift lands on the rim point. |

## Evidence

- Frontend unit: `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` →
  35 files / 272 passed (the 10 `lib/toolOutline.test.ts` + 5 `components/ReferenceScaleEditor.test.tsx`
  scenarios including the tip snap and the Shift ray).

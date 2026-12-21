# Design — m30-cutout-limits

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | A cutout drag is clamped with **the same wall margin and padding gap as a tool outline**: `clampBodyTranslation([footprint], others, fit, …)` where `others` are the **other** tools' outlines. The owning tool is never a limit (the pinch notch straddles it by design). | No clamp (M29 — the complaint: a slot crosses the wall and the ribs); a wall-only clamp (a slot would still cut into the rib between two pockets). | `BinEditor cutout limits`: wall stop at x = 28.6 (6.6 margin + 22 half-foot), gap stop at x = 73 (100 − 5 − 22), own tool not a limit (30, 40 lands exactly). |
| D2 | The footprint of a cutout is **its plan-view polygon in bin mm, rotated about its centre**: a 24-gon for a circle/cylinder, the rotated bounding rectangle for square/rectangle/filleted/rounded square/stadium (a stadium's corner is slightly inside that rectangle, so the check is conservative there). | Using the raw `radius`/`width` (no rotation, no shape); an exact stadium polygon (more code, same result to the millimetre at the wall). | `cutoutFootprint` used by both clamps; the tests' numbers use the 44 x 26 rectangle (22 / 13 half-extents). |
| D3 | A **tool drag checks its cutouts too**: the body is `[outline, ...cutout footprints]`, so when a straddling notch reaches the wall or the padding first, the drag stops there (outline at 8.6, cutout at 28.6 instead of the outline at 6.6). | Clamping only the outline (a notch straddling the outline poked past the wall when its tool was pushed to the wall). | 4th test: outline min x = 8.6, cutout x = 28.6 with the drag at −200 mm. |
| D4 | A cutout (or tool) that **already violates** a limit is left free to move out: the clamp only applies when `bodyPlacementIsValid(…, 0, 0)` holds — the same rule the tool drag has used since M13. | Clamping unconditionally (a stale layout could not be dragged back). | same guard as the tool drag (existing code path); `paddingViolations` banner unchanged. |

## Notes

- `clampTranslation` / `placementIsValid` are unchanged; the new `clampBodyTranslation` /
  `bodyPlacementIsValid` sit beside them and reduce to the same thing for one polygon.
- The tool editor (no bin in view) is unchanged — the limits only exist in the bin.

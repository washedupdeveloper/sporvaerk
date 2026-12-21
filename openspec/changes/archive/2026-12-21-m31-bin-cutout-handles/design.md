# Design — m31-bin-cutout-handles

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The selected cutout in the bin editor shows the same handles as in the tool editor: 4 corner grips + rotate handle on a stem for the rectangular family (pill, rounded square, square-as-rect, rectangle), one edge grip for circle/sphere and a rotate handle for a square. Sizes come from the bin's `handleR` / `handleOffset` (0.45 and 0.8 of `handleR`, stem `handleOffset`). | A single scale handle only (no aspect control); the tool's bbox-style corner arcs (those rotate the tool, not cutouts). | `BinEditor.cutoutHandles.test.tsx`: `grips()` has length 4 for a pill; the rotate handle turns it. |
| D2 | Corner drags resize with the **opposite corner pinned** (`resizeRectCutout(anchor, pos, rotation)`, the same helper as the tool editor) — the centre moves as the rect grows; round shapes use `resizeRoundCutout` (centre-to-mouse). | Centre-anchored growth (would jump the cutout when the anchor side moves). | 2nd test: grip at (52,53) -> (62,63) gives 54 x 36 at (35,45), top-left (8,27) fixed. |
| D3 | **Limits on resize**: if the candidate footprint breaks the wall keep-out or another tool's padding (and the starting size was valid) the drag is scaled back toward the starting size with a 10-step binary search over the lerp of orig -> candidate geometry; the cutout stops growing at the limit. | No clamp (the M30 limit could be jumped by resizing); refusing the whole resize past the limit (a jumpy handle). | 3rd test: width 87, centre x 51.5, right edge <= 95. |
| D4 | **Limits on rotate**: the turn uses `snapRotationDegrees` (7 degree quarter-turn magnet, Shift frees it); a candidate rotation whose footprint is invalid is **not applied** — the rotation holds at its last valid value. | Clamping the angle (non-monotone for rotated footprints); shrinking to fit a turn (a turn should not resize the notch). | 4th test: the (30,20) pill turned 90 would span y = -2..42, so rotation stays 0. |
| D5 | Selection on pressing a handle (same as pressing the hole body); handles only when the editor is in Select mode. | Handles always visible (clutter, and clicking a handle in Text mode would swallow the click). | `activeTool === 'select'` gate in the canvas; `selectHole()` in the test helper presses the cutout first. |

## Notes

- Tool drags, hole drags and their limits (M10/M30) are untouched.
- Rotation drag does not move the cutout: `hole-rotate` uses the centre captured at mousedown.

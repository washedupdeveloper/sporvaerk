# Cutout resize and rotate handles in the bin editor

## Why

M29 made every cutout its own body in the bin view; M30 gave its drag the bin's limits.
The owner asked to "continue with recommendations and leftovers": the leftover was the
ability to change a cutout's size and angle in the bin view, not only in the tool editor.

## What Changes

- `frontend/src/components/BinEditorCanvas.tsx`: for the selected cutout — four corner grips
  (`data-testid="cutout-resize-handle"`) and a rotate handle on a stem
  (`data-testid="cutout-rotate-handle"`) for the rectangular family; one edge grip and, for
  a square, a rotate handle for the round shapes (same layout as the tool editor's handles,
  sized from the bin's `handleR` / `handleOffset`).
- `frontend/src/components/BinEditor.tsx`: drag states `hole-resize` and `hole-rotate`,
  handlers `handleHoleResizeMouseDown` (pins the opposite corner in bin mm) and
  `handleHoleRotateMouseDown`, and their move branches:
  - resize: `resizeRectCutout` / `resizeRoundCutout` from `lib/cutouts`; when the candidate
    footprint breaks the wall keep-out or another tool's padding the drag is scaled back
    towards its starting size by a 10-step binary search (`lerp` between orig and candidate);
  - rotate: the 7 degree quarter-turn magnet (`snapRotationDegrees`, Shift frees it); a turn
    whose footprint breaks a limit is not applied (the rotation holds).
- tests: NEW `BinEditor.cutoutHandles.test.tsx` (4 tests: rotate to 90, corner resize
  54 x 36 at (35, 45), resize clamped at width 87 / right edge 95, turn refused at the wall).
- `patches/tracefinity-bin-cutout-handles.patch`; docs, DECISIONS row, MILESTONES M31, spec.

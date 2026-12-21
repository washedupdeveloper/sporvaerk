# Cutout parameters, a pixel-sized gizmo and glove-ready finger-slot defaults

## Why

M18 put three cutouts (pill, rounded square, sphere) on a drag-to-draw palette and they work, but:
- the selection gizmo is sized from the viewBox (`10 x zvbW / 800`), so on a wide window the
  handles are ~30 px across and the rotate button is huge next to a 24 mm-thick pill;
- the press shows a default-size (40 x 20 mm) draft that is bigger than the cutout the release
  actually places after a short drag;
- a cutout can only be changed by dragging a handle; there are no typed parameters;
- the finger slot's default 20 mm thickness is not sized against hand/glove anthropometry.

## What Changes

- `frontend/src/components/ToolEditorCanvas.tsx`: the gizmo (corner handles, rotation handle
  and stem, the outline's rotation zones) is sized in CSS pixels from the measured canvas
  (`unitsPerPx = max(zvbW / pxWidth, zvbH / pxHeight)`): corner handle 6 px, rotation handle
  10 px, stem 16 px, outline zones 16 px with 6 px padding.
- `frontend/src/components/ToolEditor.tsx`: no draft is drawn on the press — the preview
  appears with the drag (the cutout the release will place); a release without a drag places
  the default at the press point. The floating cutout panel becomes a parameter editor:
  Length / Thickness, Width / Height, Corner, Radius, Side, Rotation (Enter commits, clamped
  like the drag handles), mirrored to the symmetry partner; `editHole` is one history step.
- `frontend/src/lib/cutouts.ts`: `FINGER_SLOT_THICKNESS_MM = 24` (was 20) and
  `FINGER_SLOT_LENGTH_MM = 40` for the pill default and drag thickness; `roundedSquareRadius`
  takes an explicit corner radius clamped to half the short side.
- `backend`: `FingerHole.corner_radius` (optional, mm) threaded through `ScaledFingerHole`,
  the rounded-square cutter and its chamfer (`_rounded_square_radius(w, h, corner_radius)`).
- tests: backend `test_rounded_square_corner_radius_is_parametric`,
  `test_rounded_square_corner_radius_is_clamped_to_half_the_short_side`; frontend updated
  pill expectations (24 mm thick), a no-draft-on-press test, five inspector tests.
- docs `docs/usage-tracefinity.md`, DECISIONS rows, MILESTONES M19, spec delta.

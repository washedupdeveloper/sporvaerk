# The pinch notch: 44 x 26 mm across the long edge

## Why

A finger notch sized from a single-finger hook (40 x 24 mm) dropped at the tool's centre does
nothing at pocket depth (it is already pocket) and does not fit a thumb-and-index pinch.
measured: thumb breadth 50th/95th ≈ 20/24 mm, index pad 15/18 mm → side by side 35-42 mm; the
drawer photo shows the notch as a half-moon on the long side wall of the pocket.
The tooltrace reading and the owner's foam examples agree: one notch per tool, on the long
edge, sized for the two pads.

## What Changes

- `frontend/src/lib/cutouts.ts`: `PINCH_NOTCH_LENGTH_MM = 44`, `PINCH_NOTCH_THICKNESS_MM = 26`.
- `frontend/src/components/ToolEditor.tsx` `addFingerNotch`: 44 x 26 mm stadium straddling
  the middle of the tool's long edge — top edge / rotation 0 for a wide or square outline,
  left edge / rotation 90 for a tall one — centre on the edge midpoint (which lies on the
  M26 symmetry axis, so `withCutout` keeps it a single centred notch), selected with the
  editor switched to Select mode.
- `frontend/src/components/ToolEditorToolbar.tsx`: the chip's tooltip names the pinch notch.
- tests: `ToolEditor.test.tsx` — wide/square chip (44 x 26 at (10, 0), panel Length 44) and
  tall outline chip (44 x 26, rotation 90, at (0, 20)).
- `patches/tracefinity-pinch-notch.patch`; docs, DECISIONS row, MILESTONES M27, spec delta.
  The 40 x 24 pill remains the default for a drawn pill and the Cutout menu entry.

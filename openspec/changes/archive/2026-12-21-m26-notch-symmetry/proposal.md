# Finger-notch symmetry across the tool

## Why

tooltrace mirrors finger pockets across the tool's centre so a notch placed on one side comes
with its counterpart on the other. In sporvaerk a notch was mirrored only while Mirror
(symmetric editing) was on — and that mode also symmetrizes the traced outline, which is not
what you want for a photo-traced tool. So a notch dropped left of centre stayed alone.

## What Changes

- `frontend/src/lib/symmetry.ts`: `centreAxis(points)` — the tool's own centre line: the
  middle of its bounding box, perpendicular to its longer side (vertical for a wide tool,
  horizontal for a tall one); `NOTCH_AXIS_MAGNET_MM = 3`.
- `frontend/src/components/ToolEditor.tsx`: notches are symmetric by default —
  - placing a cutout (drag, click, Finger notch chip): within 3 mm of the axis it is snapped
    onto it as a single centred notch; otherwise it is committed with its mirror twin
    (`reflectHole`, rotation negated). Shift on the release places a single notch.
  - dragging a notch keeps its twin reflected, creates a twin for a lone off-axis notch, and
    collapses the pair to one centred notch when the notch reaches the axis (3 mm magnet).
  - resizing, rotating, parameter edits and Delete all work on the pair.
  - when Mirror is on, the user's mirror axis is used instead of the bbox axis.
- tests: `lib/symmetry.test.ts` centre-axis case; `ToolEditor.test.tsx`: off-centre pair,
  centred near-axis notch, Shift single, draft pair; new `ToolEditor notch symmetry on move`
  describe (twin follows, collapse on axis, lone notch gains a twin, delete removes both).
- `patches/tracefinity-notch-symmetry.patch`; docs, DECISIONS rows, MILESTONES M26, spec delta.

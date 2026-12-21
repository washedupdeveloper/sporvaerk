# Cutout centring instead of mirror twins

## Why

M26 made every cutout symmetric by adding a mirror twin and dragging it along. The owner
reports: "When I drop in the Finger notch or one of the cutouts, it duplicates it and mirrors
it, when I move one the other replicates it. This is not intentional." What was wanted is the
cutout **centred on the tool** — one cutout aligned so it is symmetric across the tool — not a
pair of mirrored copies.

## What Changes

- `frontend/src/components/ToolEditor.tsx`:
  - `withCutout`: outside Mirror mode a new cutout is committed **once**, its centre
    constrained to the tool's centre line (`centreAxis`: bbox middle, perpendicular to the
    longer side). Shift (`noAlign`) keeps the spot it was placed at. No twin.
  - Mirror mode (the explicit symmetric-editing toggle) keeps its old behaviour: cutouts on
    the mirror axis are centred, otherwise a mirrored partner is added — that is the only
    place a pair is made.
  - hole drag: outside Mirror mode the drag moves the notch alone and **magnets its centre
    onto the centre line within 3 mm** (`NOTCH_AXIS_MAGNET_MM`); no twin is created, followed
    or collapsed. Mirror mode restores the partner-follows drag with its on-axis constraint.
  - resize, rotate, `editHole` and Delete act on a partner only while Mirror is on.
- tests: `ToolEditor.test.tsx` — pill drag / diagonal / sphere / rounded-square assertions
  now expect one aligned cutout (x = 10); the mirror-pair test becomes
  `aligns a notch dropped off the centre line onto it — one notch, no twin`; the draft is one
  rect again; the move describe becomes `ToolEditor cutout alignment on move` (moves alone,
  magnet at 9.5 mm, Delete removes only the selected notch).
- `patches/tracefinity-cutout-centering.patch`; docs, DECISIONS row, MILESTONES M28, spec delta.

## Notes

- Saved tools that already carry a pair from M26 keep both cutouts; delete one of them.
- The shared-channel stage (M29) remains pending the wrenches photo.

# Proposal — m42-measure-shift-and-tool-ends

## Why

M41 snaps the measure handles to the tool's rim, but the Point-to-point measure is a
two-point distance: drawing apps and CAD constrain a drag to 45 degree rays while Shift is
held, and the two points a user needs are the tool's very tip and very back. Snapping to
either rim point gives a span that is not the tool's length unless the handle happens to land
on the extreme.

## What Changes

- `frontend/src/lib/toolOutline.ts`: `toolExtremes(outline)` — the tip and back of the tool
  along the long axis of the rim's minimum-area bounding rectangle, each the mean of the rim
  points within 2 % of the axis extreme (so two jaw tips give the point between them on the
  centre line, and the two ends span the tool's full length); `constrainAngle(anchor, point)`
  — the Shift constraint: the drag vector from the other handle snaps to the nearest multiple
  of 45 degrees, its length the projection onto that ray; `nearestExtreme`; the radii
  `EXTREME_SNAP_RADIUS_PX = 24` (on screen) beside the rim's 14.
- `frontend/src/components/ImageHandleEditor.tsx`: CAD precedence while a handle is dragged —
  a tip/back within 24 screen px wins, then Shift constrains to a 45 degree ray, otherwise a
  rim point within 14 px, otherwise the pointer. Shift pressed or released mid-drag re-evaluates
  the last pointer. The tip and back are drawn as yellow circle-plus-tick markers.
- tests: `frontend/src/lib/toolOutline.test.ts` (+7: extremes, diagonal axis, fewer points,
  constrainAngle flat/45/vertical and anchor-on-point, nearestExtreme, radii) and
  `frontend/src/components/ReferenceScaleEditor.test.tsx` (+2 and the rim test re-pointed:
  tip marker, the tip snap, the Shift ray in the real editor, the far drop).
- patch `patches/tracefinity-measure-snap-outline.patch` regenerated (same file).

## Capabilities

- **Modified Capabilities**: `specs/tracefinity/spec.md` — "The measure pair snaps to the tool
  outline" gains the tip/back targets and their precedence; one ADDED requirement for the
  Shift 45 degree constraint.

## Impact

- Frontend only; no API, schema or STL change.

## Out of scope

- Snapping is not applied to the paper-corner frame (its target is the sheet edge).
- The tip and back are the ends of the long axis only; a tool whose two halves are at an angle
  (a partly open pair of pliers) still has a single axis, and the ends are flush with its
  extremes rather than the individual jaw points.
- The tip and back are not shown in the 3D bin view or used by the tracer.

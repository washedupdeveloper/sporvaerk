# Three cutouts, drawn by dragging

## Why

The cutout menu offers seven shapes — Finger hole, Circle (sphere), Cylinder (flat), Square,
Rectangle, Filleted rectangle and Stadium slot (finger) — several of which differ in details
the user cannot see before picking one. The owner asked for three: a rounded square, a
sphere and a pill, placed by dragging from one point to another, the pill the important one
(click to place, drag across the model).

The owner also asked whether a finger hole (the ball dish) should reach the cutout depth of
the rest of the container. It did not: once the pocket was deeper than the ball's radius the
sphere was centred on the top surface, so a r15 dish in a 20 mm pocket stopped at 15 mm while
every other shape cut 20 mm.

## What Changes

- `backend/app/models/schemas.py`: `FingerHole.shape` gains `rounded_square`.
- `backend/app/services/stl_generator_manifold.py`: a `rounded_square` cutter (rounded-corner
  plan profile, corner radius 20 % of the short side, extruded to the pocket depth) and its
  chamfer; the `circle` (sphere) cutter is lowered so its bowl reaches the resolved pocket
  depth (centre `depth - radius` below the top, capped at the ball's diameter with a 0.5 mm
  rim) and its chamfer ring is sized to the narrowed rim; a finger hole's rotation is cut
  with the sign the editor draws (`-rotation` in the mirrored STL frame).
- `frontend`: the cutout menu lists **Pill** (stadium, 40 x 20 mm), **Rounded square**
  (20 x 20 mm) and **Sphere** (r 15 mm) only; in a cutout mode a press starts a draw whose
  drag spans the whole shape with a live preview, and a release under 2 mm is a click that
  places the default size at the press point. The overlay draws the rounded square, the
  labels read sphere / pill / rounded square, and the click that follows a release no longer
  places a second cutout.
- tests: `tests/test_tracefinity_cutouts.py` (new check `unit-tracefinity-cutouts`),
  `src/lib/cutouts.test.ts` added to the vitest list, a `ToolEditor` drag test, the surface
  check greps the new palette, and the upstream cylinder/sphere test is updated for the new
  dish depth.
- docs `docs/usage-tracefinity.md`, DECISIONS, MILESTONES M18, spec delta.

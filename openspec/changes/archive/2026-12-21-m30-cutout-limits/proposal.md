# Finger slots respect the bin's boundaries and padding

## Why

M29 let a cutout be dragged on its own but deliberately skipped the clamp ("padding is about
the tool outlines"). The owner: "the finger slots should also respect the boundaries and
limits, as the tool cutouts do. They are currently able to go beyond said boundary and
limit." A slot dragged over the wall or into the rib between two pockets cuts the wall or
breaks the padding rib, and dragging its tool can push a straddling notch past the wall too.

## What Changes

- `frontend/src/lib/padding.ts`: `bodyPlacementIsValid(polys, others, fit, w, h, dx, dy)` and
  `clampBodyTranslation(polys, others, fit, w, h, from, to)` — a body of several polygons (a
  tool outline and its cutouts) checked one polygon at a time against the wall and `others`,
  binary-searching the furthest valid offset (same 10 iterations as `clampTranslation`).
- `frontend/src/lib/cutouts.ts`: `cutoutFootprint(fh)` — the plan-view polygon of a cutout in
  bin mm: a 24-gon for a circle, the rotated bounding rectangle for the rectangular family
  (conservative at a stadium's / rounded square's corners).
- `frontend/src/components/BinEditor.tsx`:
  - the cutout drag clamps its footprint to the wall margin and the gap to every other tool
    (never its own outline), starting from the drag origin, only when the origin is valid;
  - the tool drag now clamps the body `[outline, ...cutout footprints]` so a notch straddling
    the outline stops the drag when it reaches a limit first.
- tests: `BinEditor.holeDrag.test.tsx` describe `BinEditor cutout limits` (4 tests: wall
  stop at 28.6, gap stop at 73, own tool not a limit at (30, 40), tool drag stopped by its
  cutout at outline x = 8.6 / cutout x = 28.6).
- `patches/tracefinity-cutout-limits.patch`; docs, DECISIONS row, MILESTONES M30, spec delta.

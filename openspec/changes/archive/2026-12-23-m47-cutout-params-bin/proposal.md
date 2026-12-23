# Proposal — m47-cutout-params-bin

## Why

The tool editor's cutout properties panel lets you type a cutout's exact Length, Thickness,
Corner, Side, Radius and Rotation. The bin editor has no such panel: a selected cutout (or a
bin-level channel) can only be resized by dragging its grips or rotated with its handle —
so a 44 x 26 mm finger slot cannot be made exactly 50 x 30 mm in the bin view, and the
parameter fields exist in only one of the two editors.

## What Changes

- `frontend/src/lib/cutouts.ts`: `resizeCutoutTyped` (a typed patch floored at
  MIN_CUTOUT_SIZE_MM, centre kept, rectangular radius kept as the bounding half-size),
  `lerpCutout`, `fitCutoutWithin` (the growth-limit bisection the resize drag used inline —
  now one implementation both the grips and the typed fields call).
- `frontend/src/components/CutoutParamFields.tsx` (new): the cutout parameter fields, lifted
  out of `ToolEditor.tsx` and shared; `ToolEditor.tsx` renders the same component (its local
  `HoleField`/`holeInput` removed, unused imports dropped).
- `frontend/src/components/BinEditor.tsx`: a floating `cutout-params` panel at the right edge
  when a cutout is selected; `updateSelectedHole` applies a typed patch with the same
  wall/padding limits as the drag (`fitCutoutWithin`), to a tool cutout or a channel.
- tests: `lib/cutouts.test.ts` +7 (`resizeCutoutTyped`, `fitCutoutWithin`);
  `BinEditor.cutoutParams.test.tsx` (new, 3: the panel appears only with a selection, a typed
  length is applied, a typed length stops at the wall keep-out).

## Capabilities

- **Added Capabilities**: `specs/tracefinity/spec.md` — "Cutout parameters can be typed in the
  bin editor".

## Impact

- Frontend only; no API, schema or STL change.
- The tool editor's panel behaves as before (same fields, same `editHole` callback).

## Out of scope

- Typed X/Y position fields (drag moves the cutout; the grid snap still owns the move).
- The bin editor toolbar's shape/size text is unchanged.

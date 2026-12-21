# sporvaerk core: one handle editor, one depth rule, one outline

## Why

Everything sporvaerk added to Tracefinity accumulated as parallel copies of the same rules:
`ReferenceScaleEditor` restated `PaperCornerEditor`'s whole drag/zoom/pan engine (761 lines
for one interaction), the pocket-depth clamp `min(maxDepth, max(5, v))` appeared 19 times
across five files, `clampTranslation` repeated `clampBodyTranslation`'s bisection, and the
finger-hole cutter and its chamfer each defined what a stadium / rounded square / rectangle
looks like. Copies drift: a fix in one leaves the others wrong and none is tested where it
lives.

## What Changes

- frontend core
  - `lib/imageEditor.ts`: pure helpers `fitSize`, `clientToImage`, `zoomPan`, `clampZoom`,
    `insetQuad`, `middlePair` and the handle/zoom constants.
  - `components/ImageHandleEditor.tsx`: the one photo-with-handles editor (drag, rAF-batched
    updates, scroll zoom at the cursor, pan, zoom controls) with `decorate` for extra SVG.
    `PaperCornerEditor` (31 lines) and `ReferenceScaleEditor` (47 lines) become thin wrappers.
  - `lib/pocketDepth.ts`: `MIN_POCKET_DEPTH_MM`, `clampPocketDepth`, `resolvePocketDepth`
    (moved out of `lib/thickness.ts`); every inline clamp in `BinEditorToolbar`,
    `BinConfigurator` and `PlacedToolsCard` calls it.
  - `lib/padding.ts`: `clampTranslation` delegates to `clampBodyTranslation([points], …)`.
- backend core
  - `stl_generator_manifold._hole_outline_cs(fh)`: the outline of the flat finger-hole shapes
    (square, rectangle, filleted rectangle, stadium, rounded square), rotated like the hole;
    used by `_make_finger_holes` (stadium, rounded square) and `_make_finger_hole_chamfers`
    (all flat shapes), so the pocket and its chamfer cannot disagree.
- tests: `lib/imageEditor.test.ts` (7), `lib/pocketDepth.test.ts` (2) join the gate;
  `tests/test_tracefinity_core.py` (3) joins `unit-tracefinity-cutouts`;
  `thickness.test.ts` loses the moved `toolDepth` case.
- `patches/tracefinity-core-dedupe.patch` (new, registered), MILESTONES M38, spec delta.

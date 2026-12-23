# Proposal — m59-cutouts-in-the-packer

## Why

The owner reported, with a screenshot of the 2101G and a nose plier in a 7x2 bin: "When I add
elements to a bin ... and I click the 'optimize layout' button, it causes the finger holes to
protrude the allowed bin size. They overstep the allowed boundary. It shouldn't be possible."

The packers (`nest_placed_tools` and `optimise_placed_tools`) keep the cut pocket (outline grown
by the clearance) inside the wall margin and the padding apart. A tool's finger holes are carried
along, but their footprints were never part of the kept shape. The 2101G's two r15 sphere dishes
reach ~5.4 mm past its outline, so the optimiser — which packs the outline flush to the wall
margin — pushed a dish through the wall (the live bin: a dish centred 70.6 with r15 in an 84 mm
grid). The editor already clamps a cutout footprint to the wall keep-out when dragged; the
packer did not know about it. Auto-size and add-tool did not see the cutouts either, and the
padding banner only measured tool outlines.

## What Changes

- `backend/app/services/nesting.py`: `_shape_of` = the pocket ∪ outline grown by the clearance
  ∪ every finger hole footprint (`finger_hole_footprint`, the editor's `cutoutFootprint`: a
  24-gon for a circle, the rotated width × height box for the rectangular family) grown by the
  clearance. Both packers, the bounds (`_pocket_bounds` → shape bounds: grid span and
  centring) and `layout_violations` now use it.
- `backend/app/api/routes.py`: `_build_bin_from_tools` sizes the new bin from the tools'
  outlines and their cutout footprints.
- `frontend/src/lib/cutouts.ts`: `layoutExtentMm` reaches over each placed tool's finger holes
  too (auto-size).
- `frontend/src/lib/padding.ts`: `paddingViolations` measures a tool body as its outline and
  its cutout footprints against the wall and other tools' outlines.
- `frontend/src/app/bins/[id]/page.tsx`: `handleAddTool` sizes and centres the new tool by its
  body (outline + cutouts).
- tests: `tests/test_tracefinity_nesting.py` +3 (dish past the outline keeps the wall keep-out,
  sizes the grid to 3 units, keeps the 2·clearance + padding gap to another tool);
  `lib/padding.test.ts` +1, `lib/cutouts.test.ts` +1; e2e: optimise keeps the tool's finger
  slot inside the wall keep-out.
- docs, `MILESTONES.md` M59.

## Impact

- Tools with finger holes that reach past the outline now pack slightly looser: the live
  `test` bin (2101G + tool 1, padding 0) optimises to 5×3 (15 cells) instead of the 7×2 (14
  cells) that let a dish through the wall. A bin already in a violating state is flagged by
  the padding banner and fixed by **Optimise layout** / **Nest tools**.

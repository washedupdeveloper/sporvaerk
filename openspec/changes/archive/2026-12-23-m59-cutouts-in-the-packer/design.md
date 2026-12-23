# Design — m59-cutouts-in-the-packer

## One shape per tool, in the packer's currency

The packer measures everything on pockets: pocket = outline ⊕ clearance, its bounds must be
`inset + padding` from the wall and pockets at least `padding` apart. The editor clamps a
cutout's footprint to the same wall margin as an outline (`inset + clearance + padding`) and to
the same outline gap to another tool (`2 × clearance + padding`). Growing each finger hole
footprint by the clearance puts it in the pocket's units exactly: `inset + padding` from the
wall and `padding` from another tool's pocket.

So a tool's keep-out shape is `pocket ∪ outline⊕clearance ∪ ⋃ hole⊕clearance`
(`_shape_of`). Nest, optimise, the grid span, the centring and `layout_violations` all use that
one function; the footprint stays `shape ⊕ padding/2`.

The hole footprint mirrors `lib/cutouts.ts::cutoutFootprint`: a circle or cylinder is a 24-gon
of its radius; the rectangular family is the rotated width × height box (width/height default
to the diameter). The hole's own `rotation` is used as stored — the app does not add the tool's
rotation to it (the canvas and `sync_placed_tools` keep the same convention).

## What keeps the fix in place

The bin page with auto-size on recomputes the grid from `layoutExtentMm`; a cutout past the
outline had to count there too or the grid would shrink back around the outline. `handleAddTool`
computes the need and the centring from the same body. `paddingViolations` measures the body so
an existing violating bin shows the banner.

## Not done

The tool editor's own checks are untouched: its cutouts are not placed in a bin.

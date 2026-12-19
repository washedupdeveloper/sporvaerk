# Design — m2-outline2foam

## Decisions

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | Python with shapely (offset, validity), svgpathtools (SVG paths to polygons), ezdxf (R2010 DXF with layers) — the dev environment's pinned packages. | OpenSCAD (`import()` an SVG then project — loses layer names and is harder to offset with a clearance); Tracefinity fork (couples to its storage). | If svgpathtools cannot parse the SVG Tracefinity's exporter writes (unit transform, mm viewBox) — first fixture test settles it. |
| D2 | Placement: deterministic row packing with a configurable web (default 5 mm, Shadow Foam's guidance) and rotation of 90° when it helps. All coordinates in mm, y-down or y-up fixed to DXF's y-up. | Free nesting / bin packing (a solver, not the gap); manual placement only (the sheet is the point). | If a common drawer case cannot be placed although a valid layout exists, the rule is replaced by a shelf packer — recorded as a measurement. |
| D3 | All geometry in mm at 1:1: `$INSUNITS = 4`, panel at the DXF origin. | Scaling on import (the printer/cutter cannot know). | A read-back check measures the panel rectangle and fails if it is not exactly the drawer size. |
| D4 | No runtime network and no state: the app is a pure function of its arguments, so two runs produce the same DXF entities. | A project directory of intermediate files. | Two runs compared entity-by-entity in a check. |

## Measurements (to fill as tasks land)

- Pocket count of the three-outline fixture at 500×400 mm, clearances 0.4 mm.
- Time per sheet.

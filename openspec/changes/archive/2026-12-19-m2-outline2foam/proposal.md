# Outlines to a drawer-size foam cut sheet (`outline2foam`)

## Why

Tracefinity emits a per-tool SVG outline and a Gridfinity bin STL, but nothing turns
outlines into a 1:1 sheet that can be laid on shadowfoam and cut. This is the one gap the
research found (see `docs/research/gridfinity-foam.md` §0 and §5) and it is the first
artifact the storage workflow actually needs: a measured drawer, the tools that go in it, a
sheet with a panel contour and one pocket per tool, offset by a fit clearance, printed at
1:1.

## What Changes

- `packages.outline2foam` + `apps.outline2foam`: one Python entry point (dev environment's
  shapely/ezdxf/svgpathtools, from the flake pin) taking a drawer width and height, foam
  thickness, fit clearance, minimum web and one or more closed SVG outlines, writing an
  SVG and a DXF at 1:1 mm.
- Output contract: DXF layers `panel`, `pocket`, `label`; the panel is the drawer inside
  size; each pocket is the outline buffered by the clearance; a manifest JSON lists each
  placed pocket's source file, bounding box and area.
- Refusals: a tool that cannot fit the drawer, or that cannot be placed without violating
  the minimum web, is named and the tool exits non-zero.

## Out of scope

- Packing optimisation beyond a deterministic left-to-right grid with row wrapping.
- Router bevel / Kaizen second contour (design.md records the option; a later change adds it).
- Reading Tracefinity's storage directory directly: inputs are outline SVG files.
- 3D pockets and bins (`outline2bin`, M3).

# A pocket's default depth is the tool's measured thickness

## Why

M36 measures a tool's thickness from a side photo (`Tool.thickness_mm`); Q1a/Q3a of the decision
record put it on the tool and set the pocket depth to the measured thickness rounded up to
0.1 mm. Until now nothing read it: a pocket was cut at the bin's `cutout_depth` (5 mm floor,
max depth) unless the placement carried its own `depth_override`.

## What Changes

- backend
  - `app/services/thickness.py`: `effective_depth_override(depth_override, thickness_mm)` — the
    override, else the thickness, else None (the bin depth applies).
  - `app/models/schemas.py`: `PlacedTool.thickness_mm` (synced from the library tool, like points
    and holes); it is part of the placed-tool dump, so the STL cache key changes with it.
  - `app/services/bin_service.py`: `sync_placed_tools` copies `tool.thickness_mm` onto each
    placement (and reports the change).
  - `app/api/routes.py`: `_build_bin_from_tools` copies the thickness when a placement is made;
    `_generate_bin_stl` builds each `ScaledPolygon` with
    `depth_override = effective_depth_override(pt.depth_override, pt.thickness_mm)`.
  - `tests/test_tracefinity_thickness.py`: +3 (effective override order; a 9.5 mm placement in a
    20 mm bin cuts its pocket to wall top - 9.5, a thickness-less tool to wall top - 20; sync
    carries the thickness once).
- frontend
  - `lib/thickness.ts`: `toolDepth(tool, cutoutDepth, maxDepth)` — `{ depth, measured }`, the
    same 5 mm floor and max-depth clamp as the generator.
  - `components/BinEditorToolbar.tsx`: `DepthInput` takes a `defaultLabel`; the tool card's
    depth shows **Measured 9.5 mm** (line with a measured thickness and no override) and a
    matching placeholder; the reset button returns to that depth; a cutout's depth default is
    its holder tool's default (passed from `BinEditor` as `selectedHoleToolDepth`).
  - `components/BinEditorCanvas.tsx`: the cutout overlay's default depth follows
    `tool.depth_override ?? tool.thickness_mm ?? bin depth`.
  - tests: `thickness.test.ts` (+1 `toolDepth`), `BinEditorToolbar.depth.test.tsx` (+2).
- `patches/tracefinity-thickness-depth.patch` (new, registered), docs, DECISIONS row, MILESTONES
  M37, spec delta.

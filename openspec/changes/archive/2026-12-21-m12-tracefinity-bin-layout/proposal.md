# Bin layout helpers: quarter-turn rotation snapping and Nest tools

## Why

Laying out a bin with several tools meant dragging a free rotation handle with no angle
readout, then nudging tools by hand; the smallest container found for the 2101G + 4130 pair
was a 4×5 grid found by hand. Upstream 0.12.0 has no snapping, no rotation readout and no
arrange/nest action, and is not adding them.

## What Changes

- `patches/tracefinity-bin-layout.patch` (applied on top of the stadium patch):
  - backend: `BinParams.nest_padding` (mm, 0–20, default 0), `POST /api/bins/{id}/nest`
    (packs the placed tools in quarter turns, sets the grid and rotations, stores the
    padding), `services/nesting.py` (shapely packer, deterministic), auto-size adds
    `2 * nest_padding` in `_build_bin_from_tools`.
  - frontend: rotation drag snaps to quarter turns within 7° (Shift = free) and shows the
    live angle; `±90°` step buttons and a degree readout in the bin toolbar; the tool
    editor's polygon rotate snaps the same way with a readout; sidebar gains a **Padding**
    slider and a **Nest tools** button; `binFitMargin` includes the padding.
- `tests/test_tracefinity_nesting.py` (10 backend tests), `tests/e2e-tracefinity.py` nest
  scenario, frontend vitest tests (`rotation`, `binPadding`, both component suites).
- `src/planner.py`: `bin_cells(..., padding=0.0)`; the e2e passes the bin's `nest_padding`.
- `nix/tracefinity.nix`: second patch, `unit-tracefinity-nesting`, `unit-tracefinity-frontend`,
  `tracefinity-surface` greps for `Nest tools` and `rotate-readout`.
- Spec delta (ADDED requirements), docs `docs/usage-tracefinity.md`, DECISIONS D22, MILESTONES M12.

## Out of scope

- Non-quarter-turn rotations during nesting (the packer only tries 0/90/180/270).
- A per-tool padding: the padding is one bin-level value, applied around the whole group
  and between pockets.
- Re-arranging automatically on every edit; Nest runs only from the button.

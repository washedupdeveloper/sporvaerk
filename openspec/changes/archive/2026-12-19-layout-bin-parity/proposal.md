# Layout bin footprint matched to Tracefinity, M3 closed

## Why

M4's planner guessed a bin footprint of `bbox + 2·clearance + 4 mm`. Tracefinity's own
auto-sizing (`_build_bin_from_tools`) is `bbox + 2·cutout_clearance + 2·max(wall, 2.6 mm lip
inset) + 0.5 mm`, and its default `cutout_clearance` is 1.0, not the 0.4 the foam uses. Near
a 42 mm unit boundary the guess can be one cell short (e.g. a 161 mm tool: guessed 4 columns,
Tracefinity 5), so a layout could reserve a bin cell the generated bin does not fit. With the
formula matched, the planner's grid is the grid Tracefinity produces and `outline2bin` (M3)
has no job — the milestone's own falsifier closes it.

## What Changes

- `layout.planner.bin_cells` implements Tracefinity's formula: wall/lip inset 2.6 mm with the
  stacking lip (wall thickness otherwise), `cutout_clearance` separate from the foam
  `--clearance`, `+ 0.5 mm`, snapped up to 42 mm units, minimum 1.
- New `--bin-clearance MM` (default 1.0); the `gridfinity` block of the layout JSON now records
  `bin_clearance_mm`, `wall_thickness_mm` and `stacking_lip`, validated by `--check`.
- `tests/test_layout.py`: autosize-formula table (161 → 5, 160 → 4, lip on/off) and
  `--bin-clearance` controlling the footprint (14 tests).
- `e2e-tracefinity` asserts the live API's `bin_config.grid_x/grid_y` equals the layout's
  prediction for the traced fixture tool (it compares with the bin's own config values).
- `DECISIONS.md` O6 resolved, `MILESTONES.md` M3 marked closed unbuilt; `docs/usage-layout.md`
  updated.

## Out of scope

- `outline2bin` itself (not built; the falsifier fired).
- Half-grid (21 mm) bin bases and partial bins in the planner: `bin_cells` assumes whole
  42 mm units like Tracefinity's default `half_grid_base=False`.

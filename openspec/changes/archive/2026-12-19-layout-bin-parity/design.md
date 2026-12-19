# Design — layout-bin-parity

## Decisions

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | Reproduce Tracefinity's `_build_bin_from_tools` in `bin_cells`: inset `max(wall, LIP_D0+LIP_D2)` (2.6 mm with the stacking lip), `+ 0.5 mm`, `ceil(/42)`, clearance default 1.0. | Keeping the 4 mm guess (one cell short near boundaries); reading Tracefinity's constant at run time (server dependency). | The live API is the authority: `e2e-tracefinity` compares `bin_cells(tool bbox, bin_config)` with `bin_config.grid_x/grid_y`. **Measured:** tool 95.4 × 137.7 mm → Tracefinity grid (3, 4), layout (3, 4). |
| D2 | `bin_clearance` is separate from the foam `--clearance` (CLI `--bin-clearance`, default 1.0, recorded in the JSON `gridfinity` block). | One clearance for both (upstream bin default is 1.0, foam fit is 0.4). | `test_bin_clearance_sizes_the_bin_footprint`: 161 mm tool, default 5 cols, `--bin-clearance 0` → 4. |
| D3 | Close M3 `outline2bin` unbuilt and record O6 resolved. | Building a second OpenSCAD bin generator anyway (duplicate of what the e2e proves Tracefinity produces). | M3's own falsifier: the M4 layout never needs it. The e2e parity assertion is the measurement. |

## Measurements

- Layout suite: 14 passed in 2.38 s (devshell); more after the sandbox check.
- e2e: `PASS layout bin_cells predicts Tracefinity's auto-sized bin` — tool 95.4 × 137.7 mm,
  Tracefinity grid (3, 4), layout predicts (3, 4); all scenarios passed.
- Boundary rows from the formula test: 161 mm → 5 columns (old guess 4), 160 mm → 4,
  44 mm → 2, 180 × 180 → 5 × 5, 120 mm tool with lip off → 3 (with lip 4).

# layout — drawer layout planner

`layout` plans one measured drawer: a Gridfinity bin band along the top edge, and one foam
panel below it holding every remaining tool as a pocket. It reads the tool library Tracefinity
wrote (`<data-dir>/storage/<user>/tools.json`; tool points are already millimetres centred on
the origin) and writes a layout JSON plus, optionally, the M2 foam sheet.

## Run it

```bash
nix run .#layout -- \
  --drawer 500x400x60 \
  --tools ~/sporvaerk-data \
  --bin screwdriver \
  --sheet-max 600x500 \
  --out ~/sporvaerk-data/drawers/top/layout.json \
  --sheet-out ~/sporvaerk-data/drawers/top
```

Options: `--drawer WxHxD` mm (drawer inside width, height, depth), `--tools PATH` (a
Tracefinity data dir, its `storage/` dir, one user dir, or a `tools.json` file),
`--select NAME` (repeatable; default every tool in the library), `--bin NAME` (repeatable;
tool for a Gridfinity bin, the rest go to foam), `--sheet-max WxH` (largest foam sheet you
have; the panel must fit it), `--foam MM` (default 30), `--clearance MM` (foam pocket fit
allowance, default 0.4), `--bin-clearance MM` (the bin cutout clearance Tracefinity uses when
it auto-sizes a bin, default 1.0), `--web MM` (default 5), `--out layout.json`,
`--sheet-out DIR`, `--check layout.json` (validate an existing layout, exit 0/2), `--version`,
`--help`.

Exit codes: `0` ok; `1` refused (drawer too small for the bins, foam panel beyond the sheet
maximum, foam thicker than the drawer depth, a tool that does not fit the panel); `2` bad
usage or input (unknown tool, unreadable storage, several users); `3` internal schema error.

## How it lays out

Coordinates are y-up millimetres, drawer origin at its bottom-left corner.

- **Gridfinity bins** sit on 42 mm cells from the drawer's top-left. A bin's footprint is the
  one Tracefinity itself computes when it auto-sizes a bin from the tool
  (`_build_bin_from_tools`: `cols = ceil((width + 2·bin_clearance + 2·inset + 0.5) / 42)`,
  rows likewise, `inset = max(wall_thickness, 2.6 mm)` with the stacking lip — 2.6 mm at the
  defaults). The planner chooses the of the two orientations that uses fewer rows. Bins are
  shelf-packed left to right, wrapping to a new row of cells when the next one does not fit,
  and refused by name when no row remains. The `gridfinity` block of the JSON records
  `bin_clearance_mm`, `wall_thickness_mm` and `stacking_lip` so the same bin can be made in
  Tracefinity with that `bin_config`.
- **The foam panel** is the full drawer width below the bin band: height `H − rows·42`.
- Pockets in the panel are placed by `outline2foam` with the same `--clearance` and `--web`.

## The layout JSON (`schema: sporvaerk-layout/1`)

| Field | Type | Meaning |
| --- | --- | --- |
| `schema` | `"sporvaerk-layout/1"` | format identifier |
| `units` | `"mm"` | all lengths are millimetres |
| `drawer` | `{width, height, depth}` | the drawer inside dimensions, positive numbers |
| `gridfinity` | `{unit_mm: 42, bin_clearance_mm, wall_thickness_mm, stacking_lip}` | the Gridfinity grid and the bin auto-size parameters (match Tracefinity's `bin_config`) |
| `bin_zone` | `{rows, height_mm}` or `null` | rows of 42 mm cells the bins occupy at the top; `height_mm = rows·42` |
| `bins` | list | one entry per bin: `tool_id`, `tool`, `col`, `row` (cell origin, row 0 = top), `cols`, `rows`, `x_mm`, `y_mm` (bin's bottom-left in the drawer) |
| `foam` | object or `null` | `null` when every selected tool went to bins |
| `foam.panel` | `{x, y, width, height}` | the panel rectangle inside the drawer (currently always `0, 0, W, H − rows·42`) |
| `foam.foam_mm`, `foam.clearance_mm`, `foam.web_mm` | numbers | the sheet parameters (pass them to `outline2foam`) |
| `foam.tool_ids`, `foam.tool_names` | lists of strings | the tools assigned to the panel |
| `foam.pocket_count` | integer | must equal `len(foam.pockets)` |
| `foam.pockets` | list | each placed pocket: `source`, `rotation_deg`, `x`, `y`, `width`, `height`, `bbox` (in panel coordinates) |

Validation rules (`nix run .#layout -- --check FILE`): schema and units literals, positive
drawer numbers, grid unit 42, bins inside the drawer's columns/rows, `bin_zone.height_mm =
rows·42` and `null` only when there are no bins, foam panel inside the drawer, pocket count
matching, pockets inside the panel, and at least bins or foam present.

## Verify

```bash
nix develop -c pytest -q tests/test_layout.py      # 12 scenarios, ~3 s
nix build --no-link -L .#checks.x86_64-linux.unit-layout
nix run .#layout -- --check ~/sporvaerk-data/drawers/top/layout.json
```

## Out of scope (for now)

- Importing/exporting the andymai gridfinity-layout-tool JSON (AGPL) — its schema is a
  different shape; our JSON is the contract here.
- Splitting a drawer into several foam panels when it exceeds `--sheet-max` (it is refused
  by name instead), and non-rectangular foam around a short bin band.
- Generating bin STL/3MF geometry (M3 `outline2bin` is conditional; Tracefinity generates
  bins per tool).

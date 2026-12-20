# Design — m4-drawer-layout

## Decisions

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The bin band sits at the drawer's top edge (y-up: `y = H − rows·42`), full drawer width; the foam panel is the rectangle below (`H − rows·42`). | Bins in a left strip with an L-shaped foam remainder (`outline2foam` plans a rectangle); arbitrary 2D packing (unneeded for v1). | The layout validates and the foam panel feeds `outline2foam`: `test_foam_part_feeds_outline2foam`. **Not falsified.** |
| D2 | Bin footprint: `cols = ceil((w + 2·clearance + 4 mm)/42)`, rows likewise; orientation picks fewer rows, then fewer cells, then unrotated. 4 mm is 2 mm wall each side. | Calling Tracefinity's bin auto-size live (needs a running server + auth); fixed 1×1 cells per tool. | The 180 × 30 screwdriver → 5 × 1 cells at x 0, y 358: `test_layout_for_a_500x400x60_drawer`. **Not falsified.** |
| D3 | Read the Tracefinity tool library straight from `tools.json` (`<data>/storage/<user>/tools.json`), accepting the data dir, `storage/`, a user dir or the file; several user libraries are refused by name. | Tracefinity HTTP API (server + login required); per-tool SVG exports (need ids and files first). | Points are mm centred on origin per `Tool` schema: `test_tools_path_accepts_data_dir_user_dir_and_file`. **Not falsified.** |
| D4 | The `sporvaerk-layout/1` schema is documented in `docs/usage-layout.md` and enforced by `validate()` + `--check`; no JSON Schema/lib dependency. | `jsonschema` package (would pull `rpds-py`, a Rust build, into the dev env); markdown-only schema with no validator. | `test_check_rejects_a_corrupted_layout` mutates `pocket_count`, drops `drawer`, pushes a bin out of the drawer — each refused by name. **Not falsified.** |
| D5 | `--sheet-max` refuses the layout by name instead of splitting the panel. | Silent split into several panels (changes the meaning of one drawer/layout). | `test_foam_panel_beyond_sheet_max_is_refused` → exit 1, names `500 x 358` and `400 x 300`. **Not falsified.** |
| D6 | One shared `sporvaerk-py-src` derivation (`nix/src.nix`) for both launchers. | A second copy in `layout.nix` (duplicate store paths). | Both launchers build: `nix run .#layout -- --help` and the check. **Not falsified.** |

## Measurements

- Suite: `tests/test_layout.py` 12 passed in 1.77 s (devshell); `checks.unit-layout` 12 passed
  in 1.78 s (sandbox).
- Sample 500×400×60 mm drawer with the three fixture tools, `--bin screwdriver`: bin 5 cols ×
  1 row, cell (0,0), `x_mm 0.0`, `y_mm 358.0`; `bin_zone {rows: 1, height_mm: 42.0}`; foam panel
  `500 × 358` with 2 pockets; `--check` prints `valid layout: 1 bin(s), 2 foam pocket(s)`;
  `--sheet-out` writes `sheet.dxf`, `sheet.svg`, `manifest.json`.
- Checks after the change: 11 attributes (`unit-layout` added).

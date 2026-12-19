# Tasks — m2-outline2foam

- [x] 1.1 Spec delta validated; fixtures: outlined shapes generated inside the tests (`rect_svg` writes a Tracefinity-shaped SVG with a notch) rather than committed files.
  prove: `nix run .#openspec -- validate m2-outline2foam --strict`.
- [x] 1.2 `outline2foam` CLI: parse `--drawer WxH`, `--foam`, `--clearance`, `--web`, `--out DIR`, positional SVGs; `--help`/`--version`; exit codes; validates all inputs before writing anything.
  prove: `nix run .#outline2foam -- --help` exits 0; `pytest -k help`.
- [x] 1.3 Geometry: shapely offset + validity check; placement with web; panel, pocket, label layers; DXF units mm; SVG at 1:1.
  prove: `nix develop -c env PYTHONPATH=$PWD/src pytest -q tests/test_outline2foam.py`.
- [x] 1.4 Refusals: oversized tool, impossible web, non-mm units, DOCTYPE/ENTITY; stderr names the file.
  prove: `pytest -k 'refused or impossible or units or doctype'`.
- [x] 1.5 Reproducibility: two runs, identical DXF entities.
  prove: `pytest -k reproducible` (test_two_runs_agree).
- [x] 1.6 Package + app wired in the flake; docs page `docs/usage-outline2foam.md`; gate check `unit-outline2foam`; change archived.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Suite: 10 spec scenarios pass in the pinned devshell | `nix develop -c env PYTHONPATH=$PWD/src pytest -q tests/test_outline2foam.py` | `10 passed in 1.55s` |
| Same suite as a sandbox check | `nix build --no-link -L .#checks.x86_64-linux.unit-outline2foam` | `10 passed in 1.69s` |
| App resolves from the flake and prints help | `nix run .#outline2foam -- --help` | usage lists `--drawer`, `--foam`, `--clearance`, `--web`, `--out`, `--version`; exit 0 |
| Drawer sheet written for 3 outlines | `test_drawer_sheet_is_written` | `sheet.dxf`, `sheet.svg`, `manifest.json` with 3 pockets |
| DXF panel is the drawer size, units mm | `test_dxf_panel_is_drawer_size` | 1 `panel` polyline 500.0 × 400.0 mm, 3 `pocket`, 3 `label`; `$INSUNITS = 4` |
| Clearance expands pocket | `test_clearance_expands_the_pocket` | 100 × 40 → 100.8 × 40.8 mm at 0.4 mm clearance |
| Web respected, pockets inside panel | `test_web_is_respected` | every bbox gap ≥ 5.0 mm, inside 5 mm margin |
| Oversized refused by name | `test_oversized_tool_is_refused_by_name` | non-zero, stderr names `huge.svg`, `600`, `500`, `400`; no file written |
| Two runs agree | `test_two_runs_agree` | identical layer/entity/coordinate fingerprints |
| Unsupported input refused | `test_units_not_mm_are_refused`, `test_doctype_is_refused` | exit 2 with the reason |

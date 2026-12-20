# Tasks — m4-drawer-layout

- [x] 1.1 Spec delta for the layout planner (CLI surface, placement, schema validation, refusals, determinism).
  prove: `nix run .#openspec -- validate m4-drawer-layout --strict`.
- [x] 1.2 `src/layout/storage.py`: read a Tracefinity `tools.json` from a data dir, storage dir, user dir or file; refuse several user libraries by name.
  prove: `pytest -k tools_path or several_user`.
- [x] 1.3 `src/layout/planner.py`: bin band shelf packing on 42 mm cells, foam panel below, `outline2foam` plan call, `sporvaerk-layout/1` document and `validate()`.
  prove: `nix build --no-link -L .#checks.x86_64-linux.unit-layout`.
- [x] 1.4 CLI + flake wiring: `packages.layout`, `apps.layout`, shared `sporvaerk-py-src`, `--sheet-out`, `--check`.
  prove: `nix run .#layout -- --help` and `nix run .#layout -- --check <layout.json>`.
- [x] 1.5 Docs `docs/usage-layout.md` (CLI, placement rules, JSON schema table, out of scope); change archived.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| 12 scenarios pass in the devshell | `nix develop -c env PYTHONPATH=$PWD/src pytest -q tests/test_layout.py` | `12 passed in 1.77s` |
| Same suite as a sandbox check | `nix build --no-link -L .#checks.x86_64-linux.unit-layout` | `12 passed in 1.78s` |
| App resolves and lists the planned flags | `nix run .#layout -- --help` | usage lists `--drawer --tools --select --bin --sheet-max --foam --clearance --web --out --sheet-out --check` |
| 500×400×60 drawer with three tools | `test_layout_for_a_500x400x60_drawer` | bin screwdriver 5×1 at (0,0) x 0 y 358; bin_zone {1, 42.0}; foam panel 500×358, 2 pockets; sheet files written |
| Foam part feeds outline2foam | `test_foam_part_feeds_outline2foam` | outline2foam manifest pocket count == layout foam.pocket_count (2) |
| Schema validation accepts and refuses | `test_layout_for_a_500x400x60_drawer`, `test_check_rejects_a_corrupted_layout` | `--check` valid; mutations to pocket_count, drawer, bin col refused naming the field |
| Refusals by name | `test_drawer_too_small_for_bins_is_refused_by_name`, `test_foam_panel_beyond_sheet_max_is_refused`, `test_foam_thicker_than_drawer_depth_is_refused`, `test_unknown_bin_tool_is_refused_with_the_available_names` | exit 1/2 with the drawer or panel size and the tool/flag named; no JSON written |
| Determinism | `test_layout_is_deterministic` | two runs produce identical JSON bytes |
| Storage path forms and ambiguity | `test_tools_path_accepts_data_dir_user_dir_and_file`, `test_several_user_libraries_are_refused_by_name` | all four forms accepted; two users refused naming alice and bob |
| Sample end-to-end run | `nix run .#layout -- --drawer 500x400x60 --tools DATA --bin screwdriver --out layout.json --sheet-out sheet` | 1 bin, 2 foam pockets on 500×358; `--check` valid; sheet.dxf/svg/manifest.json written |

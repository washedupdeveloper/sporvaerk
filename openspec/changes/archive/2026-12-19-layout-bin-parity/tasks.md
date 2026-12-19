# Tasks — layout-bin-parity

- [x] 1.1 Spec delta for the bin footprint rule, the `--bin-clearance` option and the live parity assertion.
  prove: `nix run .#openspec -- validate layout-bin-parity --strict`.
- [x] 1.2 `layout.planner.bin_cells` implements Tracefinity's auto-size formula; `--bin-clearance` added; `gridfinity` block records clearance/wall/lip and `validate()` checks them.
  prove: `nix build --no-link -L .#checks.x86_64-linux.unit-layout`.
- [x] 1.3 Tests: autosize table (161/160/44/180×180/120 lip on-off), `--bin-clearance` effect on a 161 mm tool; suite 12 → 14.
  prove: `nix develop -c env PYTHONPATH=$PWD/src pytest -q tests/test_layout.py`.
- [x] 1.4 `e2e-tracefinity` compares the live API's auto-sized bin grid with `bin_cells` for the traced tool (PYTHONPATH set to the shared src).
  prove: `nix build --no-link -L .#checks.x86_64-linux.e2e-tracefinity`.
- [x] 1.5 `DECISIONS.md` O6 resolved (M3 closed unbuilt), `MILESTONES.md` M3 status, `docs/usage-layout.md` updated; change archived.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| 14 layout scenarios pass | `nix develop -c env PYTHONPATH=$PWD/src pytest -q tests/test_layout.py` | `14 passed in 2.38s` |
| Live Tracefinity bin matches the planner prediction | `nix build --no-link -L .#checks.x86_64-linux.e2e-tracefinity` | `PASS layout bin_cells predicts Tracefinity's auto-sized bin` — tool 95.4 x 137.7 mm, Tracefinity grid (3, 4), layout predicts (3, 4); `all scenarios passed` |
| Boundary sizes snap like Tracefinity | `test_bin_cells_follow_tracefinity_autosize_formula` | 161 → (5,1), 160 → (4,1), 44 → (2,1), 180×180 → (5,5), 120 mm lip off/on → 3/4 cols |
| `--bin-clearance` is separate from the foam clearance | `test_bin_clearance_sizes_the_bin_footprint` | 161 mm tool: default 5 cols, `--bin-clearance 0` → 4 |
| JSON records the bin sizing and validates | `test_layout_for_a_500x400x60_drawer` | `gridfinity = {unit_mm 42, bin_clearance_mm 1.0, wall_thickness_mm 1.6, stacking_lip True}`; `--check` passes |

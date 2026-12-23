# Tasks — m59-cutouts-in-the-packer

- [x] 1.1 Spec delta: a finger hole is part of its tool's keep-out in the layout; auto-size,
  add-tool and the padding banner see the cutouts.
- [x] 1.2 Backend tests `tests/test_tracefinity_nesting.py` +3 + red proof against the old tree.
- [x] 1.3 Frontend tests `lib/padding.test.ts` +1, `lib/cutouts.test.ts` +1 + red proof.
- [x] 2.1 `nesting.py`: `finger_hole_footprint`, `_with_finger_holes`, `_shape_of`; packers,
  bounds and `layout_violations` use it.
- [x] 2.2 `routes.py`: `_build_bin_from_tools` includes cutout footprints.
- [x] 2.3 Frontend: `layoutExtentMm`, `paddingViolations`, `handleAddTool`.
- [x] 2.4 New patch `tracefinity-cutouts-in-the-packer.patch`, last in the chain; e2e check
  that optimise keeps a finger slot inside the wall keep-out.
- [x] 2.5 docs, `MILESTONES.md` M59.
- [x] 2.6 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red proof (backend) | `pytest tests/test_tracefinity_nesting.py` against the pre-change backend | 3 failed, 26 passed (dish at y 67 r15 in an 84 mm grid; grid 2 units; gap 0.0 mm) |
| Backend unit | `pytest -q tests/test_tracefinity_nesting.py` after the change | 29 passed |
| Backend suite | `pytest` on all `tests/test_tracefinity_*.py` | 90 passed |
| Live shape | `optimise_placed_tools` on the live `test` bin (2101G + tool 1, padding 0) | 5x3 (15 cells), `layout_violations` [], no hole out of the keep-out |
| Red proof (frontend) | `vitest run src/lib/padding.test.ts src/lib/cutouts.test.ts` with the old lib files | `flags a cutout that breaks the wall keep-out or the padding gap` failed |
| Frontend unit (targeted) | `pnpm exec vitest run src/lib/padding.test.ts src/lib/cutouts.test.ts` | 2 files / 40 passed |
| Frontend unit (all) | `pnpm exec vitest run` in the scratch tree | 79 files / 708 passed (was 706) |
| Typecheck | `pnpm exec tsc --noEmit` | rc=0 |
| Nix unit check | `unit-tracefinity-nesting` | 29 passed (was 26) |
| Nix frontend check | `unit-tracefinity-frontend` | 51 files / 401 passed |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; e2e all scenarios passed incl. `nest keeps the tool's finger holes inside the wall keep-out` and `optimise layout keeps the tool's finger holes inside the wall keep-out`; openspec validate 11 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `b2d61da`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `6f2079c`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` 200 `{"status":"ok"}`; system `5bgfn08ypj7vf8wxjz7vn5mli3x53cww-nixos-system-workstation-26.11.20261020.5adc508` |

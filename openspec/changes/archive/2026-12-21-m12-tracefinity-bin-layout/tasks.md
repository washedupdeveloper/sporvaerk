# Tasks — m12-tracefinity-bin-layout

- [x] 1.1 Patch `patches/tracefinity-bin-layout.patch`: backend `services/nesting.py`, `BinParams.nest_padding`, `POST /api/bins/{id}/nest`, auto-size padding; frontend rotation snap/readout (bin + tool editor), sidebar Padding + Nest tools; spec delta (ADDED requirements); docs, DECISIONS D22, MILESTONES M12.
- [x] 1.2 Backend unit tests: `tests/test_tracefinity_nesting.py` (schema bounds, grid formula, quarter turns, padding to wall and between pockets, determinism, holes/rings travel).
  prove: `nix build .#checks.x86_64-linux.unit-tracefinity-nesting -L`.
- [x] 1.3 Frontend unit tests: `rotation.test.ts`, `binPadding.test.ts`, `BinConfigurator.padding.test.tsx`, `BinEditorToolbar.rotation.test.tsx` run inside the build.
  prove: `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L`.
- [x] 1.4 Surface + e2e: built bundle greps (`Nest tools`, `rotate-readout`); e2e nest scenario (padding gaps, quarter turns, determinism, reload, watertight STL, 400 on empty bin); `layout.bin_cells` padding parameter.
  prove: `nix build .#checks.x86_64-linux.tracefinity-surface -L`; `nix build .#checks.x86_64-linux.e2e-tracefinity -L`.
- [x] 1.5 Live check on phoenix: `nixos-rebuild switch` on a branch; the served UI carries the new controls; the nest endpoint answers on the running service.
  prove: curl of the served bundle grep; `POST /api/bins/{pliers-combo}/nest` measured on a copy.
- [x] 1.6 Archived, gate green.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Delta validates | `nix run .#openspec -- validate --all --strict` | `Totals: 10 passed, 0 failed (10 items)` |
| Nest unit tests | `nix build .#checks.x86_64-linux.unit-tracefinity-nesting -L` | `11 passed in 2.28s` |
| Frontend unit tests | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | `Test Files 10 passed (10)`, `Tests 68 passed (68)` |
| Surface check | `nix build .#checks.x86_64-linux.tracefinity-surface -L` | PASS: help is side-effect free, version 0.12.0, unknown args refused, stadium slot shipped, birefnet-lite default, nest and rotation readout shipped |
| E2E | `nix build .#checks.x86_64-linux.e2e-tracefinity -L` | `all scenarios passed` — 13 nest scenarios incl. gap 2.15 mm at 2 mm padding, 4×4 grid, deterministic, reload drift < 1e-6 mm, watertight STL 576 871.9 mm³; `PASS no children survive the launcher` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Live | phoenix `nixos-rebuild switch --flake .#workstation`; `curl http://127.0.0.1:3000/bins/<id>` chunk greps; `POST /api/bins/<probe>/nest` | service `active`, health 200, ui 200; served chunks contain `Nest tools` (0sv6s9lk_smdp.js) and `rotate-readout` (35-qmi648s--m.js); probe bin 6×3 → nest p=2 → **5×3, rotations 180°/0°**, `nest_padding 2.0`, probe deleted; the user's `pliers-combo` left untouched (4×5, rotations 86.35°/91.72°) |

## Measured on the real pair (bahco-4130 + bahco-2101g, clearance 1.0, inset 2.6)

- padding 0 → grid 4×3 (12 cells), rotations [180°, 0°], 0.16 s
- padding 1–3 mm → grid 5×3 (15 cells), 0.14–0.15 s
- hand layout (pliers-combo) was 4×5 (20 cells) — so padding 0 saves 8 cells
- zero invariant violations at every tested padding

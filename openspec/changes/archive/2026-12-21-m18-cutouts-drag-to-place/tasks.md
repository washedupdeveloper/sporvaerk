# Tasks — m18-cutouts-drag-to-place

- [x] 1.1 `backend/app/models/schemas.py`: `FingerHole.shape` gains `rounded_square`.
- [x] 1.2 `backend/app/services/stl_generator_manifold.py`: `_rounded_square_radius`, `_sphere_dish_depth`, `_sphere_rim_radius`, `SPHERE_RIM_MARGIN_MM`; `rounded_square` cutter + chamfer; the ball dish lowered to the resolved pocket depth (capped at 2r − 0.5 mm) with the chamfer ring on the rim; finger-hole rotation negated in the mirrored STL frame; upstream `backend/tests/test_cylinder_shape.py` updated for the new dish depth.
- [x] 1.3 `frontend`: `EditMode` = sphere / rounded_square / pill; menu lists Pill, Rounded square, Sphere; `cutoutFromDrag`, `roundedSquareRadius`, `isRectangularCutout` + `rounded_square`, overlay draws the rounded square; `startCutoutDraw` on press (canvas or cutout), `draw` drag in `handleMouseMove`, the release commits through `dragHoles`, the click after a release is ignored; labels sphere / pill / rounded square.
- [x] 1.4 `patches/tracefinity-cutouts.patch` (applied last), `nix/tracefinity.nix`: patch list, surface greps `Rounded square`/`Pill`/`Sphere`, new `unit-tracefinity-cutouts` check, `src/lib/cutouts.test.ts` in the vitest list.
- [x] 1.5 tests: `tests/test_tracefinity_cutouts.py` (10 cases), `src/lib/cutouts.test.ts` (8 new cases), `ToolEditor.test.tsx` (6 drag cases).
- [x] 1.6 docs `docs/usage-tracefinity.md`, DECISIONS rows, MILESTONES M18, spec delta.
- [x] 1.7 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Backend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-cutouts -L` | 10 passed in 1.25 s; the patch applies last in `applyPatches` |
| Geometry probe (pre-test) | `/tmp/m18_probe.py` against `/tmp/tf-work/backend` | rounded square 20x20 z 30..50.01; sphere r15 @20 floor 30.0, r5 @20 floor 40.5 = top − 9.5, r15 @10 floor 40.0; rot30 max-x vertex (19.82, −5.67); chamfer 30.28 = 2·rim + 2 and 22.0 |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 15 files / 126 tests passed (`cutouts.test.ts` 17 tests incl. 8 new; `ToolEditor.test.tsx` 30 tests incl. 6 drag tests) |
| Surface proof | `nix build .#checks.x86_64-linux.tracefinity-surface -L` | PASS, message names three cutouts drawn by dragging |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks) |
| Live (phoenix) | `nix flake update sporvaerk` -> d276860, `sudo nixos-rebuild switch --flake .#workstation` (commit aaa6657) | pushed 3fca748..d276860; service active; `/health` 200, UI 200 |
| Live frontend | fetched `/_next/static/chunks/44w8z-9ibs_no.js` (HTTP 200, 48 KB) from the launcher's `kq5vhqwss…-tracefinity-frontend-0.12.0` | `Pill` x2, `Rounded square` x2, `Sphere` x2; `Stadium slot (finger)` nowhere in the build |
| Live backend source | the launcher's `br6hd45j…-tracefinity-0.12.0-src` | `rounded_square` 6 hits in `backend/app/services/stl_generator_manifold.py` |
| OpenSpec | `nix run .#openspec -- validate --all --strict` | 9/9 after archive (+3 added, -1 removed) |

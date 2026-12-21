# Tasks — m19-cutout-parameters

- [x] 1.1 `frontend/src/components/ToolEditorCanvas.tsx`: gizmo sized from `unitsPerPx` measured with a ResizeObserver (corner handle 6 px, rotation handle 10 px, stem 16 px, outline zones 16 px + 6 px padding).
- [x] 1.2 `frontend/src/components/ToolEditor.tsx`: no draft on the press; the draft appears from the drag; a release without a drag commits the default at the press point; the floating cutout panel is a parameter editor (`HoleField` + `editHole`, Enter commits, mirrored under symmetry, one history step).
- [x] 1.3 `frontend/src/lib/cutouts.ts`: `FINGER_SLOT_THICKNESS_MM = 24`, `FINGER_SLOT_LENGTH_MM = 40`; `roundedSquareRadius(w, h, cornerRadius?)` (clamped to half the short side); overlay draws the explicit corner radius.
- [x] 1.4 `backend`: `FingerHole.corner_radius`, `ScaledFingerHole.corner_radius`, `_rounded_square_radius(w, h, corner_radius)` in the cutter and the chamfer.
- [x] 1.5 tests: backend 2 corner-radius cases; frontend: pill expectations 24 mm, no-draft-on-press, 5 inspector tests, `roundedSquareRadius` explicit/clamped cases.
- [x] 1.6 `patches/tracefinity-cutout-params.patch` (applied after the cutouts patch); `nix/tracefinity.nix` patch list.
- [x] 1.7 docs `docs/usage-tracefinity.md`, DECISIONS rows, MILESTONES M19, spec delta (MODIFIED the palette requirement + 2 ADDED requirements).
- [x] 1.8 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Backend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-cutouts -L` | 12 passed in 0.48 s (2 new: explicit corner radius = circle area / clamped to half the short side; upstream field-survival test still walks `FingerHole.model_fields`) |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 15 files / 133 tests passed (ToolEditor 36 tests: 5 inspector, 1 no-draft-on-press; pill defaults 24 mm) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks) |
| Live (phoenix) | `nix flake update sporvaerk` -> 4388be2, `sudo nixos-rebuild switch --flake .#workstation` (commit 8b2be17) | pushed d276860..4388be2; service active; `/health` 200, UI 200 |
| Live bundle | `/_next/static/chunks/2e8wiobkje5u3.js` (HTTP 200, 51 KB) from the launcher's `df1p72rdb…-tracefinity-frontend-0.12.0` | `Cutout length`, `Cutout thickness`, `Corner radius`, `Cutout rotation`, `Rounded square` |
| Live gizmo (browser, 764 x 385 px canvas) | selected a stadium cutout, read the handle radii against `unitsPerPx = 2.1489` | 4 corner handles at 12.89 units = **6 px**; rotation handle 21.49 units = **10 px**; inspector labels Length / Thickness / Rotation |
| Live backend source | launcher's `4arbzzlb…-tracefinity-0.12.0-src` | `corner_radius` 4 hits in `stl_generator_manifold.py` (cutter + chamfer + helper) |


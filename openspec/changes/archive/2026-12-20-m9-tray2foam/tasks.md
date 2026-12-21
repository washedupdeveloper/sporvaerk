# Tasks — m9-tray2foam

- [x] 1.1 Spec delta: new capability `tray2foam` (tray → foam sheet, depth/base checks, integrity).
  prove: `nix run .#openspec -- validate m9-tray2foam --strict`.
- [x] 1.2 `src/tray2foam/` (`foam.py`, `__main__.py`), `nix/tray2foam.nix` (`packages`/`apps.tray2foam`, `checks.unit-tray2foam`), flake import; `tests/test_tray2foam.py` (13 scenarios).
  prove: `nix build .#checks.x86_64-linux.unit-tray2foam -L`.
- [x] 1.3 Real end-to-end on the Bahco 4130 photo: Tracefinity (isnet and birefnet-lite) → scaled outline → `outline2tray` bin → `tray2foam` foam sheet; figures in `design.md`.
  prove: `nix run .#outline2tray -- --out ~/tools-data/bahco-4130/bin …`; `nix run .#tray2foam -- --tray ~/tools-data/bahco-4130/bin --out ~/tools-data/bahco-4130/foam`.
- [x] 1.4 Docs: `docs/usage-tray2foam.md`; `docs/usage-tray.md` (foam rebuild + measured run); `DECISIONS.md` D19; `MILESTONES.md` M9; `ARCHITECTURE.md`; `docs/workflow.md`.
- [x] 1.5 Change archived, gate green.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Delta validates | `nix run .#openspec -- validate m9-tray2foam --strict` | `Change 'm9-tray2foam' is valid`; `validate --all --strict` 9 passed, 0 failed |
| Unit scenarios | `nix build .#checks.x86_64-linux.unit-tray2foam -L` | `13 passed` |
| Real photo → outline | Tracefinity service (systemd, 127.0.0.1:3000) POST upload/corners/trace `isnet` + `birefnet-lite` | one polygon each (256 / 241 pts), 1.81 s / 14.06 s, traced length 282.0 mm → rescaled to 120 mm (factor 0.42673) |
| Outline vs photo alpha | IoU script against the PNG alpha | area 2382 / 2387 mm² vs 2374 mm²; IoU 0.811 (0.868 after best shift −0.19, −0.75 mm) |
| Bin built | `nix run .#outline2tray -- --out ~/tools-data/bahco-4130/bin --tool-depth 21 --min-floor 3 …` | 3 × 4 cells, 4 units, 125.5 × 167.5 × 28 mm; STL watertight, 154 158 tris, bbox 125.5 × 167.5 × 32.1; bin.sc 520 638.44 mm³ (+ pocket 2575.05 × 21 = 574 714.43) |
| Foam sheet | `nix run .#tray2foam -- --tray ~/tools-data/bahco-4130/bin --out ~/tools-data/bahco-4130/foam --foam 30` | panel 125.5 × 167.5, pocket bbox [7.6, 7.6, 89.37, 128.40], `cut.base_mm` 9.0, 10 mm note printed |
| Gate | `nix flake check --keep-going` | `all checks passed!` |

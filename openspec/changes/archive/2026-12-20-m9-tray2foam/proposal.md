# Shadow foam from a tray (tray2foam)

## Why

The same traced outline can be produced as either a Gridfinity bin (`outline2tray`, M8) or a
shadow-foam cut-out (`outline2foam`, M2). The missing seam is converting an already-built
tray: a foam block that takes the bin's place must be cut to the bin's outer footprint, with
the pockets at the bin's positions and at the bin's pocket depth. `tray2foam` reads the tray
output directory and writes that cut sheet: `sheet.dxf` (cut file), `sheet.svg` (1:1 print
with the check strip) and `manifest.json`.

## What changes

- New capability `tray2foam` (M9): `nix run .#tray2foam -- --tray DIR --out DIR [--foam 30]`
  reads `manifest.json` and `pocket-<i>.svg` from an `outline2tray --out` directory and writes
  the `outline2foam` sheet format: panel = the bin's outer footprint, pockets = the tray's
  pockets shifted by the lip margin, cut depth and base recorded under `cut`.
- Reuses `outline2foam.sheet` (`Sheet`, `Pocket`, `write_dxf`, `write_svg`, `check_separation`).
  `tray2foam` refuses a manifest whose `bbox_mm` disagrees with its own `pocket-<i>.svg` by
  more than 0.05 mm; refuses `--foam` not thicker than the pocket; notes (stderr) when the base
  left under the pocket is under 10 mm (Shadow Foam's guide).
- `tests/test_tray2foam.py` (13 scenarios): `checks.unit-tray2foam`.
- `docs/usage-tray2foam.md`; `docs/usage-tray.md` section "Rebuild the tray as shadow foam"
  with the measured Bahco 4130 end-to-end run; `DECISIONS.md` D19; `MILESTONES.md` M9;
  `ARCHITECTURE.md`, `docs/workflow.md`.

## Out of scope

- Redrawing the layout: the pockets stay at the tray's positions (`outline2foam` is the tool
  for a fresh shelf-packed drawer sheet).
- Router bevel / Kaizen second contour, G-code generation, foam lamination depth advice
  beyond the base note.

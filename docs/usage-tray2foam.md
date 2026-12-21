# tray2foam — rebuild a Gridfinity tray as a shadow-foam cut sheet

`tray2foam` takes the output directory of `outline2tray` (a SolidCraft Gridfinity bin with the
traced pockets) and writes the same thing as **shadow foam**: a 1:1 cut sheet whose panel is
the bin's outer footprint and whose pockets are the bin's pockets at the bin's positions, to
the bin's pocket depth. A foam block cut from it replaces the printed bin in the same drawer
cell.

## Run it

```bash
nix run .#tray2foam -- \
  --tray ~/tools-data/bahco-4130/bin \
  --out  ~/tools-data/bahco-4130/foam \
  --foam 30
```

Outputs in `--out` (all millimetres, 1:1):

- `sheet.dxf` — the cut file: layers `panel` (the foam block outline, the bin's outer
  footprint), `pocket` (one closed polyline per pocket, holes included) and `label`
  (`<tool> <rotation>deg`). `$INSUNITS = 4` (mm), y-up.
- `sheet.svg` — the printable template: panel + pockets at 1:1 with a 22 mm check strip below
  the panel holding a 100 mm ruler, a 3 in ruler and "PRINT AT 100%".
- `manifest.json` — the `outline2foam` manifest (`drawer`, `foam_mm`, `clearance_mm`,
  `web_mm`, `page`, `rulers`, `layers`, `pockets` with `points`) plus `source: "tray2foam"`,
  the tray it came from (`tray.cells`, `tray.height_units`, `tray.outer_mm`, `tray.margin_mm`)
  and the cut record: `cut.tool_depth_mm`, `cut.foam_mm`, `cut.base_mm`.

Options: `--tray DIR` (required — the `outline2tray --out` directory), `--out DIR` (required,
must not be the tray directory), `--foam MM` (sheet thickness, default 30, must be greater than
the bin's pocket depth), `--version`, `--help`.

Exit codes: `0` ok; `1` the foam is not thicker than the pocket; `2` bad usage, no readable
`manifest.json`, a pocket SVG missing, or a manifest `bbox_mm` that disagrees with its pocket
SVG by more than 0.05 mm; `3` an internal placement problem.

## How it keeps the tray's geometry

`outline2tray` placed each pocket in the bin's interior and wrote it as `pocket-<i>.svg` in
pocket-centre coordinates with y negated (for SolidCraft's `insert_svg`). `tray2foam` reads
the pocket back as `(cx + margin + sx, cy + margin − sy)` — `cx, cy` the pocket's bbox centre
from `manifest.json` — so the foam sheet carries the identical polygon, checked against the
manifest's `bbox_mm` (0.05 mm). Then it reuses `outline2foam.sheet` to write the sheet
(`check_separation` still runs: pockets stay inside the panel with the web kept).

## Foam cutting: what the files are for, and what formats tooling wants

There is no special "foam format". Foam is cut from a 2D contour, and shops and machines take
one of three 2D vector formats:

| How you cut it | File | Notes |
| --- | --- | --- |
| By hand, scalpel (the Shadow Foam method) | `sheet.svg` printed at **100%** | Verify the 100 mm and 3 in rulers with a caliper first; cut around the line with the blade held 90° to the foam, re-cut to depth, peel the laminated layers, leave ~10 mm base (this run: 21 mm pocket in 30 mm foam → 9 mm base, the note says so). |
| CNC router / drag-knife | `sheet.dxf` (R2010, mm, closed LWPOLYLINEs) | One layer `panel` for the block outline, `pocket` for the cut contour, `label` for text — map panel→outline, pocket→inside, label→ignore in your CAM. A Ø3 bit cannot enter corners tighter than r1.5; a bevel needs a second contour (not generated). |
| Laser cutter | `sheet.dxf` or `sheet.svg` | EVA/PU foam laser-cuts; measure kerf (~0.1–0.2 mm) on a coupon, and the clearance is already 0.4 mm. |

Spacing, depth and base come from the Shadow Foam guide (`docs/research/gridfinity-foam.md`
§4): pockets ≥ 5 mm apart (the tray's `--web`), the pocket depth is the tool's height (21 mm
for the Bahco 4130), the sheet should leave ~10 mm at the bottom.

If you want a fresh shelf-packed drawer sheet from the trace SVGs instead of the tray's
positions, use `outline2foam --drawer WxH` (M2).

## Verify

```bash
nix build .#checks.x86_64-linux.unit-tray2foam -L   # 13 scenarios
```

## Not yet

- Router bevel (Kaizen 45°) second contour, G-code, lamination-layer counting.
- Re-packing the pockets on a drawer-sized sheet (that is `outline2foam`).

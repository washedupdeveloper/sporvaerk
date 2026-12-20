# outline2foam — outlines to a drawer foam cut sheet

`outline2foam` places traced tool outlines on a 1:1 sheet for a measured drawer and writes
the sheet as DXF (for a cutter) and SVG (for a printer or a look on screen). It reads the
SVG Tracefinity exports from its tool library (`GET /api/files/tools/<id>/tool.svg`, units mm).

## Run it

```bash
mkdir -p ~/sporvaerk-data/drawers/top
nix run .#outline2foam -- \
  --drawer 500x400 --foam 30 --clearance 0.4 --web 5 \
  --out ~/sporvaerk-data/drawers/top \
  tool-1.svg tool-2.svg tool-3.svg
```

Outputs in `--out`:

- `sheet.dxf` — layers `panel` (the drawer inside size, at the origin), `pocket` (one closed
  contour per tool, plus any interior rings) and `label` (tool file name). `$INSUNITS = 4`
  (millimetres), 1:1, y-up.
- `sheet.svg` — the printable page: the panel at 1:1, plus a 22 mm check strip below it
  holding a 100 mm ruler, a 3 in (76.2 mm) ruler and the instruction to print at 100 %. Page
  `height` is drawer height + 22 mm (`width` is the drawer width). The panel occupies the top
  `drawer_h` mm exactly.
- `manifest.json` — drawer, foam, clearance, web, `page` (width, height, `panel_y`,
  `check_strip_mm`), `rulers` (name, length, major tick, position), and each pocket's source,
  rotation, position, bounding box, area and points (mm, rounded to 4 decimals).

Options: `--drawer WxH` (required), `--foam MM` (default 30), `--clearance MM` (default 0.4),
`--web MM` (default 5, Shadow Foam's minimum spacing), `--out DIR` (required),
`--version`, `--help`.

Exit codes: `0` ok; `1` a tool cannot be placed (the message names the file and both the
tool size and the drawer size); `2` bad usage or an unreadable/unsupported SVG.

## Print the sheet at 100 %

`sheet.svg` is a print check as well as a template. Open it in a browser or a viewer, print
at **100 % scale** (no "fit to page" — Look for the "actual size" option), and measure the
two bars in the strip under the panel with a caliper: the first must read exactly 100 mm,
the second 3 in (76.2 mm). If they do not, the printer scaled the page and nothing printed
from it can be trusted. The 100 mm bar has a tick every millimetre and a numbered tick
every 10 mm; the 3 in bar has a tick every quarter inch and a numbered tick every inch.

Only `sheet.svg` carries the check strip. `sheet.dxf` is the cut file and holds the panel,
pockets and labels only — no rulers, so a laser or CNC will not cut them.

## Rules it enforces

- Every pocket is the outline (and its interior rings) buffered outward by `--clearance`, so
  a 100 × 40 mm tool becomes a 100.8 × 40.8 mm pocket at 0.4 mm.
- Pockets are placed in input order, left to right, wrapped into rows; a pocket is rotated 90°
  only when that is what makes it fit. The `--web` gap is kept between pockets and between
  every pocket and the panel edge.
- An outline that cannot fit, or cannot be placed without breaking the web, refuses the whole
  sheet — nothing is written.

## Input contract

A Tracefinity tool SVG: `<svg width="Wmm" height="Hmm" viewBox="…">` whose first `<polygon>`
is the outer contour (mm, origin-centred); further polygons are interior rings. Any other
element, non-mm units, a `transform`, or a DOCTYPE/ENTITY declaration is refused (exit 2)
rather than guessed at.

## Verify

```bash
nix develop -c env PYTHONPATH=$PWD/src pytest -q tests/test_outline2foam.py   # 14 scenarios, ~2 s
nix build --no-link -L .#checks.x86_64-linux.unit-outline2foam                # same, in the sandbox
```

## Not yet

Router bevel / Kaizen second contour, nesting beyond shelf packing, reading Tracefinity's
storage directory directly, 3D pockets (M3).

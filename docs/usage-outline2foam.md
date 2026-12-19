# outline2foam — outlines to a drawer foam cut sheet

`outline2foam` places traced tool outlines on a 1:1 sheet for a measured drawer and writes
the sheet as DXF (for a cutter) and SVG (for a printer or a look on screen). It reads the
SVG Tracefinity exports from its tool library (`GET /api/files/tools/<id>/tool.svg`, units mm).

## Run it

```bash
mkdir -p ~/toolgrid-data/drawers/top
nix run .#outline2foam -- \
  --drawer 500x400 --foam 30 --clearance 0.4 --web 5 \
  --out ~/toolgrid-data/drawers/top \
  tool-1.svg tool-2.svg tool-3.svg
```

Outputs in `--out`:

- `sheet.dxf` — layers `panel` (the drawer inside size, at the origin), `pocket` (one closed
  contour per tool, plus any interior rings) and `label` (tool file name). `$INSUNITS = 4`
  (millimetres), 1:1, y-up.
- `sheet.svg` — the same sheet at 1:1 with `width`/`height` in mm and y flipped for display.
- `manifest.json` — drawer, foam, clearance, web, and each pocket's source, rotation,
  position, bounding box, area and points (mm, rounded to 4 decimals).

Options: `--drawer WxH` (required), `--foam MM` (default 30), `--clearance MM` (default 0.4),
`--web MM` (default 5, Shadow Foam's minimum spacing), `--out DIR` (required),
`--version`, `--help`.

Exit codes: `0` ok; `1` a tool cannot be placed (the message names the file and both the
tool size and the drawer size); `2` bad usage or an unreadable/unsupported SVG.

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
nix develop -c env PYTHONPATH=$PWD/src pytest -q tests/test_outline2foam.py   # 10 scenarios, ~1.6 s
nix build --no-link -L .#checks.x86_64-linux.unit-outline2foam                # same, in the sandbox
```

## Not yet

Router bevel / Kaizen second contour, nesting beyond shelf packing, reading Tracefinity's
storage directory directly, 3D pockets (M3).

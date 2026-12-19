# Print-scale check on the foam cut sheet

## Why

tooltrace's size-check sheet exists because the cheapest way to waste a cut is a printer that
scales the page: the sheet is 1:1 in its own coordinates and the print is not. `outline2foam`
wrote a mm-exact `sheet.svg` with nothing on the page to measure, and
`docs/research/tooltrace-vs-tracefinity.md` row 8 left this as the one remaining
tooltrace-parity gap in code we own.

## What Changes

- `sheet.svg` becomes a printable page: the panel on top, plus a 22 mm check strip below it
  holding a 100 mm ruler (1 mm ticks, numbered every 10 mm), a 3 in ruler (76.2 mm, quarter-inch
  ticks, numbered every inch) and the instruction to print at 100 %. Page height is
  `drawer_h + 22` mm; the panel still occupies the top `drawer_h` mm at the same coordinates.
- `manifest.json` reports `page` (`width`, `height`, `panel_y`, `check_strip_mm`) and `rulers`.
- `sheet.dxf` is unchanged: the cut file holds the panel, pockets and labels only.
- Four new scenarios (ruler length, tick spacing, instruction text, manifest, DXF free of
  rulers): suite 10 → 14 tests.

## Out of scope

- A separate per-tool size-check PDF (tooltrace's variant) and any DXF ruler: the printed page
  now carries the check, and a machine cutting the DXF must not meet ruler geometry.
- Ruler in the panel area: the web margin (5 mm default) cannot hold labelled ticks and any
  line inside the panel would be cut or overlap a pocket.

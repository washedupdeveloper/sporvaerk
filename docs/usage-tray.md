# outline2tray — outlines into a SolidCraft Gridfinity bin with pockets

`outline2tray` turns Tracefinity tool outlines into a printable, editable tray: a **Gridfinity
bin** built by the pinned SolidCraft Gridfinity plugin (`tharje/gridfinity-solidcraft` 1.7.6,
`inside` = Solid (for custom cutouts)) with every traced outline, buffered by a fit clearance,
cut into its top face. The bin is an ordinary SolidCraft design afterwards (`bin.sc`), so it
can be opened, edited and re-exported; STL and STEP come out of the same run.

## Run it

```bash
nix run .#outline2tray -- \
  --out ~/sporvaerk-data/drawers/top/bins/tray-1 \
  --tool-depth 12 --min-floor 3 --clearance 0.4 --web 5 --margin 2.6 \
  tool-1.svg tool-2.svg
```

It writes into `--out`:

- `bin.stl` — the print mesh (binary STL).
- `bin.step` — the same design as STEP.
- `bin.sc` — the SolidCraft design: the plugin's bin features, then one `ToolPockets` sketch and
  its cut extrude. Re-run it with `solidcraft-cli run bin.sc --out again.stl`.
- `script.json` — the command script the run executed (`plugin.run` + `sketch.create` +
  `sketch.insert_svg`… + `solid.extrude` cut).
- `pocket-<i>.svg` — one placed pocket per outline (the loop written into the sketch).
- `manifest.json` — the bin (cells, height units, outer mm), the interior, the plugin (id,
  version, approval hash), the parameters and every pocket (source, rotation, centre, bbox,
  area, hole count).

Options: `--tool-depth MM` (required; how deep the pocket is cut — the tool's height in the bin,
leaving room to grab it), `--min-floor MM` (default 3; material kept under the pocket), `--clearance MM` (default 0.4),
`--web MM` (default 5; gap between pockets and to the interior edge), `--margin MM` (default 2.6;
inset from the bin edge for the stacking lip), `--cells WxD` (force a bin size), `--plugin
ZIP_OR_DIR` (default: the pinned `packages.gridfinity-plugin` through `OUTLINE2TRAY_PLUGIN`),
`--plugins-dir DIR` (keep the installed plugin instead of a throwaway folder),
`--version`, `--help`.

Exit codes: `0` ok; `1` no bin fits or SolidCraft failed; `2` bad usage or an unreadable SVG.

## How it chooses and cuts

- **Bin size.** Gridfinity cells are 42 mm; the bin's outer size is `42·n − 0.5` mm. The
  interior is the outer size less `--margin` on each side. `outline2foam`'s shelf packer places
  the buffered outlines inside the interior with `--web` between them and to the edge. The
  smallest cell rectangle (by area, searched up to 6×6) that holds every outline wins;
  `--cells` forces one.
- **Height.** `height_units = max(2, ceil((tool_depth + min_floor) / 7))`, at most the plugin's
  20 units (140 mm). The bin's solid top is at `height_units × 7` mm — the stacking lip rises
  4.1 mm above it.
- **Pockets.** All pockets are one sketch on the bin's top plane (`offset = height_units × 7`),
  each pocket SVG inserted at its placed bounding-box centre, then one cut extrude of
  `--tool-depth`. The plugin's Solid inside fills the bin up to `height_units × 7` mm; a deeper
  cut would break through the base, so `--tool-depth + --min-floor` must fit inside that height
  (the default sizing above guarantees it).
- **The pocket SVGs** carry the clearance-buffered outline (holes as white polygons after the
  outer contour) with **y negated** and a 1 mm padded viewBox. `sketch.insert_svg` flips SVG y to
  a y-up sketch and clips to the viewBox; both were measured (a vertex 5 mm outside the viewBox
  lost 12.5 mm², and an unnegated y mirrored the loop: the cut removed 27 625.8 mm³ instead of
  49 069.5 mm³).

## The plugin

The Gridfinity plugin is `packages.gridfinity-plugin`, a fixed-output derivation of
`https://github.com/tharje/gridfinity-solidcraft/releases/download/v1.7.6/gridfinity-1.7.6.zip`
(`sha256-20kqiYmoyNls+voKZr5HlTQeDgUw+qjZYKlui9wr88w=`). `outline2tray` reads the plugin's
identity, approval hash and archive hash from `solidcraft-cli`'s own report (`plugin check` for
a folder, an `exec plugin.install` dry run for a zip), installs it into a per-run plugins
folder and removes that folder afterwards. Nothing else is installed and nothing is left in
your profile.

Its `bin` entry takes, among others: `width`, `depth`, `height` (units), `inside` (`Hollow` /
`Eco` / `Solid (for custom cutouts)`), `stacking_lip`, `holes_magnet`, `placement`
(`Free spot` / `At the position`), `position_x`, `position_y`. `outline2tray` passes a centred
bin (`placement: At the position`, positions `−outer/2 − 0.25`: the plugin insets its solid by
its 0.25 mm clearance) with the stacking lip on and magnet holes off. `plugin test` on the zip
passes `bin`, `baseplate`, `drawer`, `panel` and the quick-bin entries in the sandbox.

To use the GUI instead of the CLI, install the same zip from SolidCraft's Plugins menu; the
plugin's bin dialog and Edit bin give the GUI path, and a pocket cut can then be added as any
sketch feature.

## Verify

```bash
nix build .#checks.x86_64-linux.unit-outline2tray -L   # 11 scenarios, no CAD binary
nix build .#checks.x86_64-linux.e2e-outline2tray -L    # 6 scenarios: real CLI + plugin zip, sandbox, offline
```

The e2e check builds a tray from a 100 × 40 mm L-shaped outline and asserts: the STL is
watertight, bbox = `42·w − 0.5` × `42·d − 0.5` × `height + 4.1` mm centred on the origin; the
volume removed by the cut equals `Σ pocket area × depth` within 0.05 mm³; the pocket centroid
matches the unmirrored polygon; the STEP starts with `ISO-10303-21`; the `.sc` re-evaluates to
the same solid.

## Rebuild the tray as shadow foam

The same tray converts to a foam block that replaces the bin: `tray2foam --tray DIR --out DIR
--foam 30` writes `sheet.dxf` (layers `panel`, `pocket`, `label`), a printable `sheet.svg` with
the check strip and `manifest.json` (`cut.tool_depth_mm`, `cut.base_mm`). See
`docs/usage-tray2foam.md`.

Measured on the Bahco 4130 photo (2026-12-20), end to end: `16a1002010057c3f.png` traced by
the packaged Tracefinity service (isnet 1.81 s, 256 points; birefnet-lite 14.06 s, 241 points;
traced length 282.0 mm under the synthetic A4 quad → rescaled to the spec's 120 mm), overlap
with the photo's own alpha silhouette IoU 0.811 (area 2382 vs 2374 mm²); `outline2tray
--tool-depth 21 --min-floor 3 --clearance 0.4 --web 5 --margin 2.6` → 3 × 4 cells, 4 height
units, 125.5 × 167.5 × 28 mm (+4.1 lip), pocket 120.8 × 81.77 mm rotated 90°, area
2575.05 mm²; STL watertight, 154 158 triangles, bbox 125.5 × 167.5 × 32.1 mm; `bin.sc` volume
520 638.44 mm³ = bin-only 574 714.43 − 2575.05 × 21; `tray2foam --foam 30` → foam panel
125.5 × 167.5, pocket bbox [7.6, 7.6, 89.37, 128.40], lower-case note on the 9 mm base.
The trace came from a catalogue photo without a calibration sheet: the scale is the spec sheet
length, not a measured one — a photo on A4 paper (workflow §1) is the accurate path.

## Not yet

- A parametric `.sc` (the bin is the plugin's features; edit it in SolidCraft or regenerate).
- Nesting beyond shelf packing; muliple bins in one design; a whole-drawer baseplate (the
  plugin's `drawer` entry can do that separately).
- Foam sheets (M2) and RealityScan meshes (M7a, parked).

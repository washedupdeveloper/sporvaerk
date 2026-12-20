# Design — m8-outline2tray

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| D1 | The bin is made by the pinned SolidCraft Gridfinity plugin (`tharje/gridfinity-solidcraft` 1.7.6), `entry` = `bin`, `inside` = Solid (for custom cutouts), `stacking_lip` true, `holes_magnet` false. The plugin zip is a FOD (`packages.gridfinity-plugin`) and installed into a throwaway plugins folder per run. | Re-implementing a Gridfinity bin in our own SolidCraft command script (rebuilds what the plugin already does, and loses its feet/lip/magnet dimensions); a GUI-only workflow. | `plugin test` on the zip: `bin`, `baseplate`, `drawer`, `panel`, quick bins pass in the sandbox; e2e `bin` solid 2x3x3 = `214020.4 mm³`, bbox `[-41.75,-62.75,0]..[41.75,62.75,25.1]`. |
| D2 | The bin is centred on the origin via `placement` = `At the position` with `position_x/y` = `-outer/2 - 0.25`: the plugin insets its solid by its own `clearance` (0.25 mm) from the position it is given. | `placement` = `Free spot` (position 0,0 drifts with other parts in the design); post-moving the body (the plugin's component stays put). | e2e `test_stl_is_watertight_and_centred_on_the_bin_outer_size`: STL bounds `±w/2`, `±d/2`; z = `height_units·7 + 4.1` (the stacking lip). |
| D3 | The pocket cut is one `sketch.create` at `offset = height_units·7 mm` with one `sketch.insert_svg` per pocket at its placed bbox centre, then one `solid.extrude` cut `--tool-depth` deep. | Cutting at the lip top (25.1 mm): the lip overhangs and the pocket would start in air; cutting per pocket with separate extrudes (more features, same result). | e2e `test_pocket_cut_removes_area_times_depth_from_the_solid_bin`: `v_bin − v_design` = `Σ pocket area × 12 mm` within 0.05 mm³. |
| D4 | `pocket_svg` writes **-y** and pads the viewBox by 1 mm; `insert_svg` uses `align: center` at the pocket centre. | Writing +y (insert_svg flips SVG y to a y-up sketch: the loop came out mirrored, 27625.8 vs 49069.5 mm³ removed); a viewBox equal to the bbox (insert_svg clips to the viewBox: a vertex 5 mm outside lost 12.5 mm²). | e2e `test_pocket_loop_is_not_mirrored`: the imported body's centroid matches the expected polygon centroid within 0.05 mm. |
| D5 | The bin size is the smallest cell rectangle (by area, up to 6×6) whose interior (outer − 2·`--margin`, margin 2.6 mm for the lip) holds every buffered outline with `--web`; height = ceil((`--tool-depth` + `--min-floor`)/7), at least 2 units. `--cells` forces a size. | Asking the user for cells; a single fixed bin (wastes drawer space). | unit `test_smallest_bin_is_chosen_and_rotated_to_fit`: 100×40 mm pliers → 2×3 cells, rotated 90°; e2e picks `[2, 3]` for the 100×40 fixture. |

## Reused, not rewritten

- `outline2foam.outline.load_tracefinity_svg`: the Tracefinity SVG contract (mm units, polygon
  outer + interior rings, no transforms, DOCTYPE refused).
- `outline2foam.sheet.plan`: clearance buffering (shapely buffer, mitre limit 5, quad_segs 16)
  and deterministic shelf packing with the web.

## Measured on `solidcraft-cli 0.68.0`

- `plugin check --json <zip>` prints id/name/version/approval but **no `archive` hash**; the
  `plugin.install` dry-run (`exec plugin.install '{"path":…,"dry_run":true}'`) prints both
  `approval` and `archive`, which the real install checks. `outline2tray` uses the dry-run for a
  zip and `plugin check` for an installed folder.
- `plugin.install` accepts `dry_run` (report only) and needs the matching `approval` and
  `archive` hashes to install.
- A command script in `run` cannot call a plugin entry by name (`gridfinity.bin` → "unknown
  command"); it must be `plugin.run {path, approval, entry, params}`.
- `sketch.insert_svg` ignores nothing but needs `--script-relative` for relative paths in a
  script run from another folder, and converts SVG y (down) to sketch y (up).
- The plugin's own parameter text: `inside` Eco is 0.8 mm walls, hollow feet; Solid is "filled,
  to cut your own shapes into". `outline2tray` therefore asks for Solid and cuts from the solid
  top at `height_units x 7` mm; `height_units = ceil((tool_depth + min_floor)/7)` keeps the cut
  inside that solid by construction.

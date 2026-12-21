# Design — m9-tray2foam

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | `tray2foam` reads the `outline2tray` output directory (`manifest.json` + `pocket-<i>.svg`) and writes the `outline2foam` sheet format (panel, pockets, `sheet.dxf`, `sheet.svg`, `manifest.json`). | Re-planning from trace SVGs (`outline2foam --drawer`); a second pocket format (the M8 files already hold the placed geometry). | `unit-tray2foam`: pocket bbox = tray `bbox_mm` + `margin_mm`; DXF panel = `bin.outer_mm`; `$INSUNITS = 4`. |
| D2 | The panel is the **bin's outer footprint**, not the interior: a foam block cut from the sheet occupies the same drawer cell as the bin. | Using `interior_mm` (the foam would rattle in the cell). | e2e run on the Bahco tray: manifest `drawer` = 125.5 × 167.5 = `bin.outer_mm`. |
| D3 | Pocket coordinates: `pocket_svg` wrote `(x − cx, −(y − cy))` in interior coordinates with `cx, cy` the pocket's bbox centre; `tray2foam` reverses it — `(cx + margin + sx, cy + margin − sy)` — and checks the result against `bbox_mm` within 0.05 mm. | Trusting the SVG blindly (a mirrored pocket would only show in the fit); re-rotating from `rotation_deg` (the polygon is already placed). | unit test: a manifest with a `bbox_mm` altered to `[0,0,10,10]` is refused with "does not match". |
| D4 | `--foam MM` (sheet thickness, default 30) must be **strictly greater** than the tray's `tool_depth_mm` (exit 1 otherwise); base < 10 mm prints a note on stderr but still writes the sheet. | Hard refusal for base < 10 (Shadow Foam's guide is advisory; 30 mm sheet with a 21 mm pocket is 9 mm base). | unit: `--foam 12` on a depth-12 tray → exit 1, no `sheet.dxf`; `--foam 15` → exit 0 + note, `cut.base_mm` = 3.0. |
| D5 | `--out` must differ from `--tray` (both write `manifest.json`). | Overwriting the tray record silently. | unit: exit 2 "different directory". |

## Measured (real run, 2026-12-20)

Bahco 4130 photo `16a1002010057c3f.png` (2048×1424, alpha cutout) traced through the packaged
Tracefinity service on 127.0.0.1:3000 (the M7b systemd unit) with `isnet` (1.81 s) and
`birefnet-lite` (14.06 s): one polygon each, 256 / 241 points, traced length 282.0 mm under the
synthetic A4 quad (`scale_factor` 0.14747 mm/px) — rescaled to the spec's 120 mm overall length
(factor 0.42673; scaled bbox 120.0 × 80.97 mm). Against the PNG's own alpha silhouette: area
2382 / 2387 mm² vs 2374 mm², IoU 0.811 (0.868 after a best-fit shift of −0.19, −0.75 mm) —
boundary fringes, no bridged gap (the jaw V is open and the handle V stays open).
`outline2tray` on the scaled SVG with `--tool-depth 21 --min-floor 3 --clearance 0.4 --web 5
--margin 2.6` → bin 3 × 4 cells, 4 height units, 125.5 × 167.5 × 28 mm (+4.1 lip), pocket
120.8 × 81.77 mm rotated 90°, area 2575.05 mm²; STL watertight, 154 158 tris, bbox
125.5 × 167.5 × 32.1; `bin.sc` volume 520 638.44 mm³ and 520 638.44 + 2575.05 × 21 = 574 714.43.
`tray2foam --tray …/bin --out …/foam --foam 30` → panel 125.5 × 167.5, pocket bbox
[7.6, 7.6, 89.37, 128.40], `cut.base_mm` 9.0, note printed.

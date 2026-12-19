# Design — foam-print-check

## Decisions

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | Put the check strip on `sheet.svg` itself, below the panel, page height `drawer_h + 22` mm. | A separate `check.svg` (the check is not on the sheet being printed, and proves less); rulers inside the panel (5 mm web has no room; a cutter would cut them). | A pocket's SVG coordinates must not move: pocket `pts` maps `(x, y)` to `y_svg = drawer_h - y` exactly as before. **Not falsified:** the panel drawing is byte-identical, only the page grew. |
| D2 | Strip layout: 22 mm tall; instruction on top; 100 mm bar with 1 mm minor / 10 mm major ticks; 3 in (76.2 mm) bar with 76.2/12 = 6.35 mm minor / 25.4 mm major ticks; x from 5 mm. | Only a 100 mm bar (misses inch-based printers); a 6 in bar (page width 500 mm fits 100 mm + margin, 6 in needs more room than the strip reserved). | Tick geometry asserted by test: 11 major ticks at 5+10k for the mm bar, 90 one-mm minors; ruler lines measure 100.0000 and 76.2000 user units. |
| D3 | Page y-up coordinates with the panel at `y = 22..22+drawer_h`; manifest gains `page.panel_y = 22`; pocket records stay in the panel frame. | Re-numbering the manifest into page coordinates (breaks existing `pockets[].y` meaning). | `test_manifest_reports_page_and_rulers` and the existing pocket/web tests pass unchanged. |
| D4 | DXF untouched (no check layer). | Adding rulers to DXF for consistency: a laser would cut them. | `test_dxf_has_no_check_strip`: entity types are only `LWPOLYLINE`/`TEXT`, layers only `panel`, `pocket`, `label`. |

## Measurements

- Suite: 14 passed (2.28 s in the devshell; 2.34 s as the sandbox check `unit-outline2foam`).
- `sheet.svg` for 500×400: `width="500mm" height="422mm" viewBox="0 0 500 422"`, 116 `<line>`
  elements (2 bars + 11+4 major + 90+9 minor ticks).
- The check strip is 22 mm of the page; drawer panel unchanged (pockets still at `y_svg = 400 - y`).

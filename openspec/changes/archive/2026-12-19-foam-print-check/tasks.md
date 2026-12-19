# Tasks — foam-print-check

- [x] 1.1 Spec delta for the print-scale check (ruler lengths, ticks, instruction, manifest, DXF clean).
  prove: `nix run .#openspec -- validate foam-print-check --strict`.
- [x] 1.2 Implementation: check strip constants and `Ruler`/`RULERS` in `src/outline2foam/sheet.py`, page height and y-offset in `write_svg`, `page`/`rulers` in `manifest()`.
  prove: `nix build --no-link -L .#checks.x86_64-linux.unit-outline2foam`.
- [x] 1.3 Tests: `test_print_check_rulers_are_exact`, `test_print_check_ruler_ticks_are_millimetre_spaced`, `test_manifest_reports_page_and_rulers`, `test_dxf_has_no_check_strip`; suite 10 → 14.
  prove: `nix develop -c env PYTHONPATH=$PWD/src pytest -q tests/test_outline2foam.py`.
- [x] 1.4 Docs: `docs/usage-outline2foam.md` describes the page, the strip and how to print-check; `docs/research/tooltrace-vs-tracefinity.md` row 8 marked developed; change archived.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| 14 scenarios pass in the pinned devshell | `nix develop -c env PYTHONPATH=$PWD/src pytest -q tests/test_outline2foam.py` | `14 passed in 2.28s` |
| Same suite as sandbox check | `nix build --no-link -L .#checks.x86_64-linux.unit-outline2foam` | `14 passed in 2.34s` |
| Page grows by the 22 mm strip, panel stays at the top | `test_print_check_rulers_are_exact` | `width="500mm"`, `height="422mm"`, `viewBox="0 0 500 422"` |
| Ruler lines measure 100 mm and 3 in | `test_print_check_rulers_are_exact` | `ruler-100mm` x2−x1 = 100.0, `ruler-3in` = 76.2 (abs 1e-4) |
| Instruction and ruler names on the page | `test_print_check_rulers_are_exact` | text contains `PRINT AT 100%`, `100 mm`, `3 in` |
| 100 mm bar ticks at 1 mm / 10 mm | `test_print_check_ruler_ticks_are_millimetre_spaced` | 11 majors at 5+10k, 90 minors |
| Manifest reports page and rulers | `test_manifest_reports_page_and_rulers` | `page = {500, 422, panel_y 22, strip 22}`, lengths `[100.0, 76.2]` |
| DXF carries no rulers | `test_dxf_has_no_check_strip` | layers ⊇ {panel, pocket, label}, types == {LWPOLYLINE, TEXT} |
| Sample run | `nix run .#outline2foam -- --drawer 500x400 --out … bar.svg` | 1 pocket, `sheet.svg` 500×422, 116 `<line>` elements |

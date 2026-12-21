# Tasks — m13-padding-rib

- [x] 1.1 `services/nesting.py` packs the cut pocket, grows the footprint by `padding/2`, grid formula `pocket span + 2*inset + 2*padding + 0.5`, `padding_violations` / `layout_violations` on the pockets with readable messages.
- [x] 1.2 `POST /api/bins/{id}/nest` packs the library outline at angle 0 with the generator's pocket (smoothed + clearance) so Nest is idempotent and a reload reproduces it; holes/rings from the library.
  prove: `nix build .#checks.x86_64-linux.e2e-tracefinity -L` — `nesting is deterministic`, `reload keeps the nested layout` drift < 1e-6 mm.
- [x] 1.3 frontend `lib/padding.ts` (outline-based equivalents, `paddingViolations`, `placementIsValid`, `clampTranslation`), canvas pocket band + halo + padding boundary, drag clamp, banner, Dimensions row, auto re-nest on a padding/clearance change, help text.
  prove: `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` — `padding.test.ts` 7 tests, 11 files / 75 tests passed.
- [x] 1.4 backend tests: rib is the padding not twice it; violations flagged below the padding; grid formula with padding.
  prove: `nix build .#checks.x86_64-linux.unit-tracefinity-nesting -L` — 13 passed.
- [x] 1.5 e2e measures the cut-pocket gap (2.043 mm at 2 mm padding) and the outline proxy.
  prove: `nix build .#checks.x86_64-linux.e2e-tracefinity -L` — `all scenarios passed`.
- [x] 1.6 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Root cause measured on the live bin | `measure_stl.py` on `/api/files/bins/3bb8e7ef…/bin.stl` (clearance 5, padding 5, grid 5×4) | pockets in the STL **3.988 mm** apart (expected 5); 2101G 10.54 mm from the wall, 4130 10.69 mm; the raw outline gap was 13.364 mm, outline+clearance gap 3.359 mm |
| Smoothing erosion | `bulge2.py` on both tools at clearance 1 and 5, levels 0–1 | smoothed pocket differs from outline+clearance by up to 1.099 mm at clearance 5 |
| Unit (nesting) | `nix build .#checks.x86_64-linux.unit-tracefinity-nesting -L` | 13 passed in 2.14 s |
| Unit (frontend) | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 11 files, 75 tests passed (`padding.test.ts` 7) |
| E2E | `nix build .#checks.x86_64-linux.e2e-tracefinity -L` | `all scenarios passed`; cut pocket gap **2.043 mm at 2 mm padding** (outline proxy 1.625 mm), deterministic, reload drift < 1e-6 mm, watertight STL |
| Surface | `nix build .#checks.x86_64-linux.tracefinity-surface` | PASS incl. `nest and rotation readout shipped` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Live (phoenix) | `nixos-rebuild switch` to sporvaerk `d0dc6d4`, then `07c1859` | service active, `/health` 200, UI 200; served chunk carries `padding-boundary` and `between pockets, padding needs` |
| Live nest on the real pair | probe bin `[4130, 2101g]`, clearance 5, `POST /nest` at padding 5 / 2 / 0 | p=5 → grid 5×4, rots [180, 0], **pocket gap 4.846 mm**, wall 15.22 mm; p=2 → 6×3, gap 1.686 mm; p=0 → 6×3, gap 0.0; repeat p=0 identical (idempotent); probe deleted |

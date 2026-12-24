# Tasks — m63-depth-profile

- [x] 1.1 Spec delta: thickness as a profile along an axis; the pocket floor follows it; the
  depth step is the knob for foam and printing; the profile travels with the placement.
- [x] 1.2 `app/services/thickness.py`: `silhouette_axis`, `tool_axis`, `extent_along`,
  `silhouette_stations`, `profile_stations`, `quantise_depth_up`, `depth_bands`, `merge_bands`,
  `generation_profile`.
- [x] 1.3 `app/models/schemas.py`: `ThicknessStation`, `DepthBand`, `ThicknessProfile`,
  `ThicknessProfileRequest`; `Tool` and `PlacedTool` carry the profile.
- [x] 1.4 `app/services/stl_generator_manifold.py`: `_profile_bands`,
  `_banded_polygon_cutters`, chamfer clamp, `STL_GEOMETRY_VERSION` 2 → 3.
- [x] 1.5 `app/services/polygon_scaler.py`, `app/services/bin_service.py`,
  `app/api/routes.py`: carry the profile; `POST /tools/{id}/thickness-profile`; the generator
  profile and `input_hash`.
- [x] 1.6 `frontend/src/lib/depthProfile.ts` + types/api; `ThicknessDialog` axis/step/flip;
  the Side profile card readout.
- [x] 1.7 Tests: `tests/test_tracefinity_depth_profile.py` (27), `src/lib/depthProfile.test.ts`
  (7), `ThicknessDialog.test.tsx` +2, `tools/[id]/page.test.tsx` +2.
- [x] 1.8 Surface check greps the depth-profile readout and the axis control in the bundle.
- [x] 1.9 docs `usage-tracefinity.md`, `MILESTONES.md` M63, `DECISIONS.md` row.
- [x] 1.10 Gate green, archived, committed, pushed, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Stations along an axis, the depth rule, bands, the cutter geometry, the sync, the rotation | `pytest -q /tmp/test_tracefinity_depth_profile.py` | 27 passed |
| The banding is what makes the new tests pass | banding stubbed out, 5 cutter tests | 5 of 5 failed |
| The old cutouts/thickness/channels still cut the same | `pytest tests/test_tracefinity_thickness.py tests/test_tracefinity_cutouts.py tests/test_tracefinity_channels.py` | 37 passed |
| Frontend depth rule, axis label, dialog controls, card readout | `pnpm exec vitest run src/lib/depthProfile.test.ts src/components/ThicknessDialog.test.tsx 'src/app/tools/[id]/page.test.tsx' src/lib/pocketDepth.test.ts` | 20 passed |
| The flat rule fails the new frontend tests | `depthAt` reverted to `tMax` | 3 failed |
| Types | `pnpm exec tsc --noEmit` | TSC=0 |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; `unit-tracefinity-cutouts` 74 passed; tracefinity-frontend-tests 56 files / 469 tests; `tracefinity-surface` PASS (`depth-profile`, `Profile axis` greps) |
| Frozen geometry path | `pytest tests/test_tracefinity_thickness.py tests/test_tracefinity_cutouts.py tests/test_tracefinity_channels.py` | 37 passed with the banding in place |
| Live (deploy) | phoenix `nix flake update sporvaerk` → `d1b30c0`; `nixos-rebuild switch --flake .#workstation` | phoenix commit `9a33735`; system `/nix/store/4zz85njgxpg4qg8dp7im51r7hc1an7g7-nixos-system-workstation-…`; `sporvaerk-tracefinity` active; `ss` → `LISTEN 0.0.0.0:42069`; `/health` 200; `/api/auth/status` → `{"mode":"native","setup_required":false,"authenticated":false}`; served chunk `1yqzowmghtwg4.js` md5 `da1804c2b30fdc03fce9b71af021d1ca` equal to the store build, carries `Profile axis`, `Depth step (mm)`, `Reverse the side photo`, `depth-profile` |
| Live (API, probe instance on a copy of the store) | `POST /api/tools/{id}/thickness-profile {session_id, stations: 16, step_mm: 0.1}` on Bahco 2101G-160 (thickness_mm 20.0) | 200; axis_deg 0.0; 16 stations `[5.5, 8.5, 9.2, 9.3, 13.6, 15.9, 17.6, 17.8, 17.3, 17.6, 18.6, 19.5, 20.0, 20.0, 19.4, 17.0]`; 15 bands, 14 distinct depth levels `12.8 … 20.0 mm` |
| Live (STL) | `POST /api/bins` + `/generate`, then horizontal floor z-levels read off the STL | STL watertight, 30662 faces, 167.5 × 83.5 × 32.4 mm, volume 294588.2 mm³; **14 of 14 band depths present as a floor level** at `28.0 − depth` |
| Live (flat comparison) | same tool with the profile cleared (flat 20 mm pocket) | flat pocket volume 287081.1 mm³, one floor level (z 8.0 = 20.0 mm below the wall top); the profile keeps **7507.1 mm³** of material |
| Live (negative) | `POST /api/tools/nonexistent/thickness-profile` without a cookie on the live service | 401 `not authenticated` (native auth, as designed); loopback probe instance in `AUTH_MODE=open` used for the API proof |

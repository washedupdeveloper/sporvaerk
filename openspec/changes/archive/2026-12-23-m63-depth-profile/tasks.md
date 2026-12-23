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

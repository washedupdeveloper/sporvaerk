# Design — tracefinity-stadium-finger-slot

## Decisions

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | Carry the feature as a patch applied to the pinned tag via `pkgs.applyPatches`, not a fork and not waiting upstream. | Fork (loses the pin, rebase forever); upstream-first only (no issue exists, we would be waiting). | The patch stops applying at the next tag bump — `applyPatches` fails the build, not silently. **Not falsified** at 0.12.0. |
| D2 | Semantics: `width` = overall length along local X, `height` = diameter of the ends; capsule = two semicircles of radius min(w,h)/2 joined along the longer axis. Reuses the existing `width`/`height` fields. | New `length`/`diameter` fields (schema migration); a fillet radius (not a capsule). | A tool whose saved JSON lacks the new fields must still validate: the shape literal only widens. **Not falsified:** `test_schema_accepts_stadium_and_keeps_dimensions`. |
| D3 | Chamfer uses the same `scale_top` bounding-box taper as rectangle/filleted (approximate bevel, visually correct), not an exact loft. | Exact loft between inner/outer capsule (extra geometry code for an aesthetic bevel). | Chamfer bbox must be (w+2c) × (h+2c): `test_chamfer_is_built_for_a_stadium` → 42 × 22 at c = 1. |
| D4 | Frontend treats `stadium` as part of `isRectangularCutout` (corner handles, rotation, label "W x H") and renders it separately with `rx = ry = min(w,h)/2`. | New handle code path (duplicate of corner resize). | `next build` must type-check with the patch; the built frontend must contain the label. **Not falsified:** frontend build exit 0, `tracefinity-surface` grep passes. |
| D5 | Unit proof runs upstream's own function at the module level (`_make_finger_holes`, `_make_finger_hole_chamfers`, `ManifoldSTLGenerator`) in a `python313` env with pytest, not the whole upstream pytest suite. | Running upstream `backend/tests/` wholesale (extra fixtures/deps; slow). | If the modules cannot import cleanly outside FastAPI, fall back to API-only proof. **Not falsified:** 8 tests pass in the sandbox. |

## Measurements

- Cutter volume for a 40 × 20 mm stadium at cutout_depth 10: capsule area
  (20·20 + π·10² = 714.16 mm²) × 10.01, within 2 %.
- e2e: traced-fixture bin volume 488,262.3 mm³ → 478,639.1 mm³ with the slot straddling the
  pocket edge (removed 9,623 mm³); watertight in both runs (31,816 welded faces with slot).
- Unit check time: 8 passed in 1.25 s; frontend rebuild (pnpm deps cached) succeeded.

## Open notes

- The patch is an upstream PR candidate: same diff, against `tracefinity/tracefinity` main.
- `#288` (type an exact finger-hole size) is separate; the editor still sizes by drag.

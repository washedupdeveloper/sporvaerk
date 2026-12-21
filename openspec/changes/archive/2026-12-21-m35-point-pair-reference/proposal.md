# Point-to-point reference: scale a photo without paper

## Why

The owner asked for a point-to-point measurement reference that proportionally scales the
rest of the photo, because the side-profile scan (M36) cannot put a calibration sheet in the
plane of the profile. Today the only scale path is the four paper corners
(`apply_perspective_correction`); every millimetre downstream hangs off `Session.scale_factor`.

## What Changes

- backend
  - `app/services/image_processor.py`: `MIN_REFERENCE_PX = 5`, `reference_scale_factor(p1, p2,
    length_mm) -> (mm_per_px, px_distance)`.
  - `app/models/schemas.py`: `ScaleReference`, `ReferenceRequest` (length 0..5000),
    `ReferenceResponse`; `Session.scale_mode` (`paper` | `reference`) and
    `Session.scale_reference`.
  - `app/api/routes.py`: `POST /api/sessions/{id}/reference` sets `scale_factor` to
    `length_mm / |p1 - p2|`, reuses the upload as the corrected image (no warp), keeps the
    original so the paper corners can still replace the reference; the corners route sets
    `scale_mode = "paper"` and clears the reference.
- frontend
  - `lib/reference.ts`: `referenceScale`, `parseLengthMm`, `pxLabel`, `MIN_REFERENCE_PX`.
  - `components/ReferenceScaleEditor.tsx`: two draggable handles over the photo (drag, scroll
    zoom, pan) with the measured span drawn between them.
  - `app/trace/[id]/page.tsx`: the corners step gains **Scale from: Paper corners | Measure**;
    Measure shows the length field and the `px = mm` readout, refuses a pair closer than 5 px
    before posting, and shares the post-scale flow (`afterScale()`) with the paper path.
  - `lib/api.ts`, `types/index.ts`: `setReference`, `ReferenceResponse`, `ScaleReference`.
- tests: `tests/test_tracefinity_reference.py` (7), `src/lib/reference.test.ts` (7),
  `src/app/trace/[id]/page.test.tsx` (+3 tests; the file now runs in the gate), the e2e
  reference-scaled session in `tests/e2e-tracefinity.py`.
- `patches/tracefinity-reference-scale.patch` (new, registered in `nix/tracefinity.nix`), docs,
  DECISIONS row, MILESTONES M35, spec delta.

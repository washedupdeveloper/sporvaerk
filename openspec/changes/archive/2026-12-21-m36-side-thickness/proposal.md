# Thickness from a side profile photo

## Why

Q1a/Q4 of the M35 decision record: the thickness lives on the tool (`Tool.thickness_mm`), and
the side photo, the reference pair and the silhouette stay with it. This is the first depth the
app measures itself — pockets currently take the bin's `cutout_depth` or a typed override.

## What Changes

- backend
  - `app/services/thickness.py` (new): `round_up_tenth`, `thickness_mm(p1, p2, scale)`,
    `profile_extremes(points)` — convex hull, minimum-area rectangle for the long/thickness
    axes, p1 the top of the thickest column, p2 where the hull's base edge crosses that column.
  - `app/models/schemas.py`: `ThicknessMeasurement`, `ThicknessRequest`,
    `ThicknessExtremesResponse`; `Tool.thickness_mm` / `Tool.thickness_measurement`;
    `ToolSummary.thickness_mm`; `Session.kind` (`top` | `side`, default `top`).
  - `app/api/routes.py`: `POST /upload` takes `kind=side`; `GET /api/sessions/{id}/thickness-extremes`
    returns the two points and the mm at the session scale; `POST /api/tools/{id}/thickness`
    stores the rounded mm plus the session, reference, scale and points; side sessions are
    skipped by `GET /api/sessions`.
  - `tests/test_tracefinity_thickness.py` (12 tests) in `unit-tracefinity-cutouts`; the e2e
    gains a generated side fixture (60 mm long, 5 mm shaft, 9.5 mm head, 10 px/mm).
- frontend
  - `lib/thickness.ts`: `roundUpTenth`, `thicknessMm`, `toolLengthMm` (the reference prefill).
  - `components/ThicknessDialog.tsx`: photo -> scale (reuses `ReferenceScaleEditor` and the
    M35 reference route, length prefilled with the outline's long side) -> trace + extremes ->
    two draggable thickness handles -> `Save N mm`.
  - `app/tools/[id]/page.tsx`: a **Side profile** card showing the thickness (or "Not
    measured") and the dialog; `lib/api.ts` `uploadSideImage`, `getThicknessExtremes`,
    `setToolThickness`; types.
- `patches/tracefinity-side-thickness.patch` (new, registered), docs, DECISIONS row,
  MILESTONES M36, spec delta.

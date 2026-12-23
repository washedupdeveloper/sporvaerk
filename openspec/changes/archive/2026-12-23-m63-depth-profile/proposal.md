# Proposal — m63-depth-profile

## Why

A screwdriver is 33 mm thick at the handle and 13 mm at the bit holder. The pocket was one
flat extrusion at the tool's single measured thickness (`thickness_mm`), so the thin end of a
handle-shaped tool sat in 10 mm of air and rattled, while the thick end still needed the full
depth. The side photo already measured the silhouette; only one number was taken from it.

Measured on the live side traces: Bahco 4130 Flush Cutter (13.0 mm) varies 4.0→17.4 mm along
its length; Bahco 2101G-160 (20.0 mm) varies 5.5→20.0 mm. A uniform pocket is up to 14.5 mm
too deep at the thin station.

## What Changes

- `app/services/thickness.py`: the profile along an axis — `silhouette_axis` /
  `tool_axis` (the outline's minimum-area rectangle long side, a default only),
  `silhouette_stations` (equal bands along **any** axis, thickness = perpendicular span),
  `profile_stations` (stations laid onto the tool's extent by fraction, `flip`, `t_max`
  clamp), `depth_bands` / `merge_bands` / `quantise_depth_up` (`depth(u) = (t_max + t(u))/2`,
  rounded up to a step), `generation_profile` (axis turned by the placement rotation,
  stations as fractions of the outline's extent).
- `app/models/schemas.py`: `ThicknessStation`, `DepthBand`, `ThicknessProfile{axis_deg,
  stations, step_mm, bands}`, `ThicknessProfileRequest`; carried on `Tool` and `PlacedTool`.
- `app/api/routes.py`: `POST /tools/{id}/thickness-profile` measures and stores the profile
  (default axis = the outline's long axis; any axis, flip, station count, step accepted);
  `_generate_bin_stl` builds the generator profile; `input_hash` includes the profiles.
- `app/services/stl_generator_manifold.py`: `_profile_bands` + `_banded_polygon_cutters` cut
  one prism per depth band, intersected with the pocket outline and clipped to the bin
  interior, unioned; the chamfer clamps to the shallowest band; a tool with no profile (or a
  profile that collapses to the flat depth) cuts exactly as before. `STL_GEOMETRY_VERSION`
  2 → 3 so cached STLs are rebuilt.
- `app/services/polygon_scaler.py`, `app/services/bin_service.py`: carry the profile through
  scaling and sync it to the placement.
- `frontend/src/lib/depthProfile.ts`: `quantiseDepthUp`, `depthAt`, `profileLevels`,
  `outlineAxisDeg`, `profileAxisLabel` — the same depth rule as the backend.
- `frontend/src/components/ThicknessDialog.tsx`: **Profile axis** (along the tool's length /
  across it), **Depth step (mm)**, **Reverse the side photo**; the saved profile is sent
  after the thickness.
- `frontend/src/app/tools/[id]/page.tsx`: the Side profile card reads out the profile —
  "2 depths 23.0–33.0 mm along the tool's length".

## Impact

Backend and frontend. Tools with no profile are cut exactly as before (bit-identical flat
pocket); a tool with a measured profile gets a stepped floor. The foam path (`outline2foam`,
`tray2foam`) is not changed by this milestone — it reads the tool SVG and a flat
`tool_depth_mm`; the profile is on the tool record for that follow-up.

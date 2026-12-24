# Design — m63-depth-profile

## The depth rule

`depth(u) = (t_max + t(u)) / 2`. The thickest station sits flush with the top face, so the
floor there is at the tool's radius; under a thinner station the floor rises to that station's
radius. For the Wera (33 mm handle, 13 mm chuck) that is 33 mm at the handle and 23 mm at the
bit holder — 10 mm of floor added under the chuck, and never deeper than the tool is thick.
The alternative (cut to `t(u)` everywhere) loses the tool's centre height and lets the handle
sink; the alternative (cut to `t_max` everywhere) is the defect this milestone fixes.

## One implementation, the axis a parameter

Everything lives in `app/services/thickness.py`:

- `silhouette_stations` rotates the silhouette so the axis is +x, cuts it into equal bands and
  measures the perpendicular span in each, inset by 2 % of the band width so a band's own wall
  is not counted as its thickness. `axis_deg=None` means the silhouette's own long axis; any
  direction can be passed.
- `profile_stations` lays the measured stations onto the tool's extent along the same axis by
  fraction of that extent — both views are the same physical length, so no transform is needed
  and the two ends agree without a registration step. `flip` reverses the order (a side photo
  does not say which end of the tool is which); `t_max` clamps.
- `depth_bands` computes the depth per station, rounds up to `step_mm`, and merges adjacent
  equal levels; `generation_profile` re-expresses the stations as fractions of the outline's
  extent and turns the axis by the placement rotation, so smoothing, clearance, the bin offset
  and a rotation cannot move a band edge.

The frontend mirrors exactly the three rules it needs to display (`depthAt`, `quantiseDepthUp`,
`profileLevels`) in `lib/depthProfile.ts`, the same way `lib/pocketDepth.ts` mirrors the
backend's clamp.

## Band construction

Each band is the pocket cross-section intersected with a slab across the axis, extruded from
`wall_top_z - depth` and unioned with the others (`CrossSection.batch_boolean(Intersect)` per
band, then `Manifold.batch_boolean(Add)`). Prototyped against manifold3d before the change:
two bands of a 910 mm² section at 30 mm and 21 mm give 44608.2 mm³, and slices at 0.5 / 10.5 /
19.5 / 21.5 / 29.5 / 30.5 mm give areas 0 / 910 / 910 / 1820 / 1820 / 1820 — watertight, no
staircase. A band that fails to build falls back to the flat pocket rather than losing it.
The chamfer clamps to the shallowest band, so the bevel cannot punch into a raised floor.
`STL_GEOMETRY_VERSION` goes 2 → 3 because the pocket geometry is no longer one extrusion.

## Why the flat path stays bit-identical

A tool without a profile, or whose stations all quantise to the flat depth, returns `None`
from `_profile_bands` and takes the original `extrude(cs, pocket_depth + 0.01)` path
unchanged. The 37 existing cutout/thickness/channel tests still pass against the patched
generator.

## Decisions taken, and the ones left open

- Default axis = the outline's minimum-area rectangle long side (as `thickness._axes` already
  does); the dialog offers "along" or "across" and the API takes any `axis_deg`.
- The profile is stored as stations + step + merged bands; the bands are computed at save time
  so a reader sees the cut list without re-running the rule.
- Not in this milestone: the foam path (`outline2foam` / `tray2foam` read the tool SVG and a
  flat `tool_depth_mm`); depth zones drawn in the editor for a tool with no side photo; a
  revolved cradle profile.

## Follow-up found while proving it live

`ToolUpdateRequest` has no `thickness_profile` field and the store caches the library in
memory (`_store_cache` in `routes.get_stores`), so a client can **measure or overwrite** a
profile through the API but cannot **clear** it without deleting the tool (or re-tracing it).
The Thickness dialog re-measures over the old one, which is the common case; a tool that had
its side photo deleted keeps the stale profile until re-measured. That is a deliberate gap
for a later milestone (`PUT /api/tools/{id}` with `thickness_profile: null`, `model_fields_set`
like `category`/`drawer`), not a defect in the depth rule: the profile is only read when it is
present and a tool with `None` cuts flat, which the live comparison above proves.

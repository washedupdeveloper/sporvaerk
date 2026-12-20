# Stadium finger slot in the packaged Tracefinity

## Why

tooltrace's finger pockets are capsules — a slot with semicircular ends. Tracefinity 0.12.0
ships circle, cylinder, square, rectangle and filleted-rectangle finger holes, but no
capsule, and the upstream tracker has no issue for one (see
`docs/research/tooltrace-vs-tracefinity.md`, row 6). The sporvaerk owner wants that shape
to work the same way inside Tracefinity rather than only as a round hole.

## What Changes

- A patch on the pinned tag (`patches/tracefinity-stadium-finger-slot.patch`, applied with
  `applyPatches`): `FingerHole.shape` accepts `"stadium"`; `width` is the overall length and
  `height` the diameter of the rounded ends.
- Backend geometry: `_stadium_profile_pts` builds the capsule outline; `_make_finger_holes`
  extrudes it through the pocket depth (rotated like the rectangle branch); the chamfer pass
  handles it.
- Frontend: a "Stadium slot (finger)" cutout mode (default 40 × 20 mm), drawn as a rounded
  capsule and sized with the rectangle's corner/rotation handles.
- Proof: `unit-tracefinity-stadium` (profile, cutter, chamfer, bin volume), the e2e check
  extended with an API round trip and a volume drop, the surface check grepping the built
  frontend for the new label.

## Out of scope

- A numeric size field for cutouts (upstream `#288`), and any other tooltrace gap listed in
  the comparison doc.

# A channel's top edge is chamfered like the pockets

## Why

With `cutout_chamfer` above 0 the pocket edges and every tool finger hole get a chamfered top
edge, but a bin-level channel was cut with `_make_finger_channels` on a synthetic carrier
polygon that never reached `_make_finger_hole_chamfers`, so the channel's rim stayed sharp
while everything around it was eased. The foam/DXF point from the M32 leftover list is moot:
Tracefinity has no DXF or foam export (foam cut sheets come from the planner's `outline2tray`
-> `tray2foam` flow, which never sees a bin or a channel).

## What Changes

- `backend/app/services/stl_generator_manifold.py`:
  - new `_channel_carrier(config)` (the synthetic outline-less `ScaledPolygon` that carries
    the bin's channels; `_make_finger_channels` uses it);
  - the chamfer pass appends the carrier to the polygon list handed to
    `_make_finger_hole_chamfers`, so every channel gets the same top-edge chamfer as a finger
    hole (per-channel `depth_override` clamps it to depth - 1 mm).
- `tests/test_tracefinity_channels.py`: 3 tests added — the channel chamfer ring (64 x 30 mm
  at the wall top, z 28..30.01), the depth clamp (a 4 mm override resolves to the 5 mm minimum pocket, so chamfer 5 mm is cut at 4 mm, 68 mm wide at the top), and a
  generated bin where the chamfer removes the tool chamfer plus > 50 mm3 for the channel.
- docs, DECISIONS row, MILESTONES M34, spec delta (ADDED requirement).

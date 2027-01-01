# r108-label-surface-and-wall-push: labels keep the margin even against the wall

## Why

Two defects were left after r107. The surface rule put a label inside the interior on the
tray floor (`label_top_z - cutout_depth`), but the bin is a solid block there — the interior
top face is the wall top — so a label inside the interior engraved into air. And
`label_shifts` only tried the line-of-centres move, so a label whose keep-out box touches the
wall could not give way and the layout answered 409.

## What Changes

- `geom::margin::nudge`: the `separate` move when it stays inside the bounds, else the
  shortest of the four axis moves that clears the ring's bounds; None when nothing does.
  `label_shifts` uses it and answers None only when a label truly cannot settle.
- `geom::lib`: a label's surface is the wall top inside the interior rect, the lip top on the
  rim band (was the tray floor inside the interior).
- Tests: a label inside the interior of a lipped bin adds its area times depth; a label on
  the rim band stands on the lip top; a label pinned against the wall gives way along y.

## Out of scope

- Label-vs-channel and label-vs-label separation (pockets are the anchors; the wall keep-out
  and the pocket margin ring are enforced).
- The UI drag guard still tests the anchor point, not the glyph rectangle.

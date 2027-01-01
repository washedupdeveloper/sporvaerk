# r106-label-keepout: labels obey the wall keep-out like channels

## Why

Channels and pockets are clamped into the inner keep-out (`inset + clearance + padding`)
through `channel_centre_bounds`; labels were placed wherever the anchor was, including on
the wall band.

## What Changes

- `geom::text::label_extents(label, outer_w, outer_h)` — the rotated text's half-extents,
  the quantity the keep-out rule works on (the label equivalent of `Cut::half_extents`).
- `api`: the layout route clamps label anchors with `channel_centre_bounds` and the same
  `margin` expression the channels use; the `?rings=1` answer carries the clamped labels.
- `ui`: `RingsResult.labels`; `BinStep` adopts the answered labels the way it adopts the
  answered channels.
- Specs: ADDED backend requirement.

## Out of scope

- Label-vs-pocket-margin separation (a label may still sit inside a tool's margin band).
- The UI drag clamp; the API answer snaps the label on save.

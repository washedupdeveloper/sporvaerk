# r107-label-tool-margin: labels keep the tool margin

## Why

r106 put labels behind the wall keep-out like channels, but a label could still sit inside a
pocket's margin band (the padding / 2 ring every tool keeps clear).

## What Changes

- `geom::margin::label_shifts(boxes, bounds, pockets, padding)`: reuses `margin_footprint`,
  `separate` and `axis_push`; pockets anchor, labels give way; None when unsettleable.
- `api`: the layout route runs it after the wall clamp; 409 "a label cannot keep the tool
  margin in this bin"; the rings answer returns the resolved labels.
- `ui`: a label drag refuses a preview whose anchor lands inside a tool's margin ring
  (`pointInRing`, reusing the ring the tool drag already uses).

## Out of scope

- Label-vs-label separation and label-vs-channel bands in the API; the UI guard checks the
  anchor point, not the full glyph rectangle.

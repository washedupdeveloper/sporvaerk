## ADDED Requirements

### Requirement: A label keeps the wall keep-out like a channel

`POST /api/bins/layout` MUST clamp every label's anchor into the wall keep-out with the same
rule channels use: the anchor plus the text's half-extents (`label_extents`, rotated) stays
`inset + clearance + padding` from the wall via `channel_centre_bounds`. `?rings=1` MUST
return the clamped labels, and the UI MUST adopt them.

#### Scenario: A label near the wall is pulled inside the keep-out

- **WHEN** labels sit at x 2 with the margin rule at 11 mm
- **THEN** the answered anchor is 11 + the label's half-width

#### Scenario: The rings answer carries the clamped labels

- **WHEN** a layout is asked for with labels and `?rings=1`
- **THEN** the answer's `labels` array holds the clamped anchors

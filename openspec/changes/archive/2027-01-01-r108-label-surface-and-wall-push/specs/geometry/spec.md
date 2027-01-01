## REMOVED Requirements

### Requirement: A bin label is text raised on or engraved into the top face

**Reason**: the surface rule changed — the bin is a solid block, so a label inside the
interior stands on the wall top; only the rim band carries the lip top.

**Migration**: none; the requirement is re-added below with the corrected surfaces.

## ADDED Requirements

### Requirement: A bin label is raised on or engraved into the surface it sits on

`BinSpec.labels` MUST carry text labels: text, anchor (`x_mm`, `y_mm`), `rotation_deg`, `size_mm`, `depth_mm`, `family` (the bundled DejaVu Sans or Serif Bold) and `mode`. Glyphs MUST be outlined, flattened, wound with counters as holes, centred, turned and extruded by `depth_mm`: `raised` unions on the surface, `engraved` cuts it. The surface is the wall top inside the interior rect, and the lip top on the rim band with a stacking lip. Empty text adds nothing.

#### Scenario: A label lays out as rings with an area

- **WHEN** a label of "AB" at 1.4 mm is laid out
- **THEN** its rings cover 1.2128 mm² for both the sans and the serif face

#### Scenario: An engraved label removes its area times its depth

- **WHEN** a 1.4 mm "AB" label at depth 1 mm is engraved into a 1 x 1 bin
- **THEN** the bin loses its text area times 1 mm of volume

#### Scenario: A raised label adds its area times its depth

- **WHEN** the same label is raised instead
- **THEN** the bin gains its text area times 1 mm of volume

#### Scenario: A lipped bin raises its label from the lip top

- **WHEN** a raised label sits on the rim band of a bin with a stacking lip
- **THEN** it stands 4.4 mm above the wall top and adds its area times depth

#### Scenario: A label inside the interior stands on the wall top

- **WHEN** a label's anchor is inside the interior rect of a lipped bin
- **THEN** it stands on the wall top, not the lip top

#### Scenario: An empty label adds nothing

- **WHEN** a label's text is blank or its depth is 0
- **THEN** the bin's volume is unchanged

## MODIFIED Requirements

### Requirement: A label gives way to a pocket's margin ring

A label MUST NOT enter any pocket's margin ring (the pocket grown by `padding / 2`). `margin::label_shifts` takes label footprint boxes and keep-out bounds, pushes each label out of every ring reusing the `separate` and `axis_push` moves, falls back to the shortest axis move that clears the ring when the line-of-centres move would leave the bounds, and answers None when a label cannot settle.

#### Scenario: A label on a pocket is pushed clear of the margin

- **WHEN** a 20 x 10 label sits on a 40 x 40 pocket at padding 5
- **THEN** it moves out of the pocket's margin ring

#### Scenario: A label pinned to the wall gives way along the free axis

- **WHEN** the label box touches a pocket's margin ring with its keep-out box at the wall
- **THEN** it moves in y only and stays inside its bounds

#### Scenario: A label that cannot keep the margin gives up

- **WHEN** the pocket's margin ring fills the label's keep-out
- **THEN** `label_shifts` answers None

## ADDED Requirements

### Requirement: The layout route keeps labels out of the tool margin

`POST /api/bins/layout` MUST clamp label anchors into the wall keep-out (the channel rule)
and then keep each label out of every pocket's margin ring with `label_shifts`, the pockets
being the anchors. A label that cannot be settled MUST answer 409. `?rings=1` MUST return the
resolved labels.

#### Scenario: A label on a pocket gives way

- **WHEN** a label sits on a tool's pocket at padding 5 in a 3 x 2 bin
- **THEN** the answered label sits clear of the pocket's margin ring

#### Scenario: A label that cannot keep the margin is refused

- **WHEN** a 30 mm label sits on the only pocket of a 2 x 1 bin
- **THEN** the answer is 409

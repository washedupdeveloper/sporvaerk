## ADDED Requirements

### Requirement: Cutout rotation snaps to quarter turns

Dragging a cutout's rotation handle or drawing a pill MUST snap the angle to the nearest quarter turn (0/90/180/270 degrees) when it is within the 7-degree window the bin editor uses, with Shift held to keep the raw angle. The typed Rotation field stays exact.

#### Scenario: Dragging the rotation handle near 90 degrees

- **WHEN** the rotation handle is dragged to 88 degrees from the hole's orientation
- **THEN** the cutout's rotation is 90 degrees; with Shift held the same drag gives 88

#### Scenario: Drawing a pill near an axis

- **WHEN** a pill is drawn at 1.7, 88.3, 178.3 or 271.7 degrees
- **THEN** its rotation is 0, 90, 180 or 270; at 11.3 degrees it stays 11.3

#### Scenario: Snapping can be switched off while drawing

- **WHEN** a pill is drawn at 1.7 degrees with `snapAngle: false` (Shift held)
- **THEN** its rotation is 1.72 degrees

#### Scenario: Typed rotation is not snapped

- **WHEN** the Rotation field is typed as 88
- **THEN** the cutout's rotation is 88 degrees

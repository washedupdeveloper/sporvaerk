## REMOVED Requirements

### Requirement: A finger notch is symmetric across the tool by default

**Reason**: superseded — M26's mirror twin pairs were not intended ("it duplicates it and mirrors it, when I move one the other replicates it"); a cutout is now one cutout centred on the tool's centre line.
**Migration**: cutouts already saved as a mirror pair keep both holes; delete the unwanted one. Mirror (symmetric editing) still mirrors cutouts across its axis when switched on.

## ADDED Requirements

### Requirement: A cutout is centred on the tool's centre line by default

A cutout MUST be placed as one cutout, its centre aligned to the tool's own centre line — the middle of its bounding box, perpendicular to the longer side — so it sits symmetric across the tool; Shift keeps the spot it was placed at. Dragging moves it alone and magnets the centre onto that line within 3 mm. Only while Mirror (symmetric editing) is on is a cutout mirrored, as a pair; outside Mirror mode Delete removes only the selected cutout.

#### Scenario: A cutout dropped off the centre line is moved onto it

- **WHEN** a pill is drawn with its centre 25.7 mm left of the centre line x = 10
- **THEN** one cutout is saved, at x = 10 (same y, length and thickness); no twin is created

#### Scenario: Shift keeps the spot it was placed at

- **WHEN** Shift is held during the drag
- **THEN** the cutout is saved at the spot it was drawn, still alone

#### Scenario: Dragging moves one cutout

- **WHEN** a notch at (-15, 10) is dragged to (-7, 14)
- **THEN** one cutout remains, at (-7, 14); no twin is created or moved

#### Scenario: The drag magnets onto the centre line

- **WHEN** a notch is dragged to x = 9.5, inside the 3 mm magnet of the line x = 10
- **THEN** its centre snaps onto x = 10

#### Scenario: Delete removes only the selected cutout

- **WHEN** Delete is pressed on one of two cutouts while Mirror is off
- **THEN** only that cutout is removed

#### Scenario: The centre line follows the tool's longer side

- **WHEN** the outline is 40 x 20 or 20 x 40 mm
- **THEN** the line is vertical at x = 20 or horizontal at y = 20, respectively

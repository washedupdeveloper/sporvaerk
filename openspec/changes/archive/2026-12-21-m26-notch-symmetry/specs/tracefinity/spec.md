## ADDED Requirements

### Requirement: A finger notch is symmetric across the tool by default

Placing a cutout MUST keep it symmetric about the tool's centre line — the middle of its bounding box, perpendicular to the longer side. A notch landing within 3 mm of that line snaps onto it as one centred notch; any other is committed with a mirror twin reflected across the line. Dragging keeps the twin reflected and collapses the pair on the axis; a lone off-axis notch gains a twin; Delete removes both. Shift on release places one notch.

#### Scenario: An off-centre notch is placed with its mirror twin

- **WHEN** a pill is drawn with its centre 25.7 mm left of the vertical centre line x = 10
- **THEN** two stadium cutouts are saved: the drawn one at -15.7 and its twin at 35.7, same width and height, distinct ids

#### Scenario: A notch near the centre line is centred and alone

- **WHEN** a pill is placed 2.14 mm right of the axis
- **THEN** one cutout is saved, its x snapped to 10

#### Scenario: Shift places one notch

- **WHEN** Shift is held during the drag
- **THEN** the notch is saved alone off the axis

#### Scenario: The twin follows when the notch is dragged

- **WHEN** the -15 notch of the pair is dragged 8.57 mm right
- **THEN** the twin moves to the reflection of the new position

#### Scenario: Dragging onto the axis collapses the pair

- **WHEN** the notch is dragged to 9.5 mm, inside the 3 mm magnet of the axis
- **THEN** one cutout remains, centred at x = 10

#### Scenario: A lone off-axis notch gains a twin

- **WHEN** a single off-axis notch is dragged
- **THEN** a mirrored twin is created and follows

#### Scenario: Deleting a notch removes its twin

- **WHEN** Delete is pressed on one member of a mirrored pair
- **THEN** both cutouts are removed

#### Scenario: The centre line follows the tool's longer side

- **WHEN** the outline is 40 x 20 or 20 x 40 mm
- **THEN** the axis is vertical at x = 20 or horizontal at y = 20, respectively

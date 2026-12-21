## ADDED Requirements

### Requirement: The Finger notch chip places a pinch notch on the long edge

The Finger notch button MUST add one 44 x 26 mm stadium cutout (thumb and index pads side by side) straddling the middle of the long edge: centre on the top edge, rotation 0, for a wide outline (width >= height); centre on the left edge, rotation 90, for a tall one — half inside, half opening the pocket wall, on the symmetry axis so it stays one centred notch, selected, in Select mode.

#### Scenario: A wide (or square) tool gets the notch on its top edge

- **WHEN** Finger notch is clicked on a 20 x 20 mm outline
- **THEN** one stadium cutout is added: 44 x 26 mm, rotation 0, at (10, 0), the parameter panel open on it

#### Scenario: A tall tool gets the notch on its left edge

- **WHEN** Finger notch is clicked on a 20 x 40 mm outline
- **THEN** one stadium cutout is added: 44 x 26 mm, rotation 90, at (0, 20)

#### Scenario: The notch is one, not a pair

- **WHEN** the chip places the notch at the edge midpoint
- **THEN** the notch centre lies on the symmetry axis and no mirror twin is added

# Tracefinity spec delta — m47

## ADDED Requirements

### Requirement: Cutout parameters can be typed in the bin editor

A selected cutout or finger channel in the bin editor MUST open a parameter panel with the
typed dimensions its shape has — Length, Thickness, Corner, Side, Radius, Rotation. A typed
value MUST be floored at 1 mm, keep the cutout's centre, and stop where the wall keep-out or
another tool's padding is reached, as the resize grips do.

#### Scenario: The panel opens for a selected cutout only

- **WHEN** a cutout is pressed in the bin editor
- **THEN** the parameter panel shows its shape name and its fields; with nothing selected the
  panel is absent

#### Scenario: A typed length is applied to the selected cutout

- **WHEN** 52 is typed in the Length field of a 44 x 26 mm pill at (63, 42) in a 126 x 84 mm bin
- **THEN** the cutout is 52 x 26 mm, centred at (63, 42)

#### Scenario: A typed length stops at the wall keep-out

- **WHEN** 400 is typed in the Length field of a pill centred at x = 30 in a 126 mm bin with a
  6.6 mm wall margin
- **THEN** the width stops at 46.8 (30 - w/2 = 6.6) and the centre is unchanged

#### Scenario: A typed size is floored at the minimum

- **WHEN** 0.2 is typed in a Width or Height field
- **THEN** that dimension becomes 1 mm (a Radius floors at 0.5 mm)

#### Scenario: A typed rotation and corner are taken

- **WHEN** 45 is typed in Rotation and 6 in Corner of a rounded square
- **THEN** the cutout's rotation is 45 and its corner_radius is 6

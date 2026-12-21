## ADDED Requirements

### Requirement: A pocket's default depth is the tool's measured thickness

A placed tool without its own depth override MUST be cut at its measured thickness (`thickness_mm`, synced onto the placement), else at the bin's cutout depth; the generator's 5 mm floor and max depth still apply. The bin editor MUST show that default — a Measured N mm chip and a matching placeholder — on the tool and on each of its cutouts.

#### Scenario: The generator cuts to the override, else the thickness, else the bin depth

- **WHEN** a placement without an override whose tool measured 9.5 mm sits in a bin with cutout depth 20 mm at wall top 28 mm
- **THEN** its pocket floor is at 18.5 mm, while a placement whose tool has no thickness gets the 20 mm depth (floor at 8 mm)

#### Scenario: Sync carries the tool's thickness to the placement

- **WHEN** sync runs on a placement whose library tool carries thickness 9.5 mm
- **THEN** the placement stores thickness_mm 9.5 and reports changed once, then not

#### Scenario: The editor shows the measured thickness as the default

- **WHEN** a tool with thickness 9.5 mm and no override is selected in a bin with cutout depth 20 mm
- **THEN** the chip reads "Measured 9.5 mm" and the placeholder is 9.50; with an override of its own the chip is gone and reset returns to 9.50

#### Scenario: The default clamps like the generator

- **WHEN** the thickness is 2 mm, or 99 mm against a maximum depth of 21 mm
- **THEN** the default is 5 mm, or 21 mm

# Tracefinity spec delta — m56

## MODIFIED Requirements

### Requirement: Cutout defaults are named recommended sizes with the hand they fit

Each cutout default MUST be presented as a recommended size with the hand it is sized for
and the basis for the number: the cutout menu shows the size and a note that says they are
recommended defaults, and the selected cutout's panel offers **Use recommended · <size>**
with a "Fits …" line and a `?` carrying the basis. The basis for a hand-sized cutout MUST
name the median adult hand it is taken from (50th-percentile widths: index 15.2 mm, middle
15.4 mm, thumb 16.4 mm) and state that a 95th-percentile finger with a glove still clears;
a cutout with no hand rule MUST say so. Any size stays draggable and typeable.

#### Scenario: The table's sizes are the ones a click places

- **WHEN** the recommended table is read
- **THEN** its sizes equal the `lib/cutouts` constants (40 × 24, 44 × 26, 60 × 26, 30, 20 × 20)
  and each entry names its hand and its basis

#### Scenario: The cutout menu calls the sizes recommended

- **WHEN** the Cutout dropdown is opened
- **THEN** the note says the sizes are the recommended defaults for a bare hand or a work
  glove, and the Pill item's title names the hand it fits

#### Scenario: The panel resets a cutout to its recommended size

- **WHEN** a 52 × 30 pill is selected and **Use recommended · 40 × 24 mm** is clicked
- **THEN** the pill is 40 × 24 with radius 20, and the panel reads "Fits a bare hand or a
  work glove" with an "About the recommended size" `?`

#### Scenario: A sphere offers the recommended 30 mm dish

- **WHEN** a 4 mm-radius sphere cutout is selected
- **THEN** the panel offers **Use recommended · 30 mm** and clicking it sets the radius to 15

#### Scenario: The pill's basis is the median adult hand

- **WHEN** the pill's basis is read
- **THEN** it names the median adult hand (index 15.2 mm, middle 15.4 mm), the 50th
  percentile, the ~4 mm glove allowance and that a 95th-percentile finger still clears

#### Scenario: The pinch notch's basis is the median thumb and index

- **WHEN** the pinch notch's basis is read — the coach's `?` tooltip shows it
- **THEN** it names the median adult thumb (16.4 mm) and index finger (15.2 mm) and the
  44 mm span with clearance

#### Scenario: The sphere's basis names the median finger

- **WHEN** the sphere's basis is read
- **THEN** it names the median adult finger (~15 mm) against the ~28–30 mm opening, and the
  rounded square still reports no hand rule

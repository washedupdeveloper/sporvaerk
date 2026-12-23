# Tracefinity spec delta — m55

## ADDED Requirements

### Requirement: Cutout defaults are named recommended sizes with the hand they fit

Each cutout default MUST be presented as a recommended size with the hand it is sized for
and the basis for the number: the cutout menu shows the size and a note that says they are
recommended defaults, and the selected cutout's panel offers **Use recommended · <size>**
with a "Fits …" line and a `?` carrying the basis. Any size stays draggable and typeable.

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

### Requirement: A first-run coach offers the finger notch on a tool with no cutout

On a tool editor with no cutout, a coach MUST name the recommended finger notch (44 × 26 mm,
fits a bare hand or a work glove) with the basis behind a `?`, offer **Add the recommended
notch** (which drops it) and **Not now**, and MUST remember the choice so it does not return.

#### Scenario: The coach shows on an empty tool and adds the notch

- **WHEN** the tool editor renders with no finger holes and **Add the recommended notch** is
  clicked
- **THEN** a 44 × 26 stadium cutout is added and the coach is gone

#### Scenario: The coach stays away once there is a cutout or after a dismissal

- **WHEN** the tool already has a cutout, or the dismissal key is stored
- **THEN** no coach is rendered

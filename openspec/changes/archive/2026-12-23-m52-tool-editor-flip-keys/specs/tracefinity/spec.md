# Tracefinity spec delta — m52

## ADDED Requirements

### Requirement: The tool editor's outline transforms have keys

The tool editor MUST bind Shift+H (flip horizontal), Shift+V (flip vertical) and Shift+A
(auto-orient) to the same handlers as their toolbar buttons, list them in the `?` dialog,
show the chord on the buttons, and do nothing (without swallowing the event) when the page
offers no auto-orient or one is already running.

#### Scenario: Shift+H and Shift+V flip the outline on each axis

- **WHEN** Shift+H then Shift+V are pressed with an asymmetric outline
- **THEN** the points are mirrored left-right (a corner at (4, 10) moves to (18, 10)) and
  then top-bottom (to (4, -3))

#### Scenario: Shift+A asks the page to auto-orient and turns by the returned angle

- **WHEN** Shift+A is pressed with an `onAutoRotate` that resolves 30
- **THEN** it is called once and the outline is rotated by the returned angle

#### Scenario: Shift+A without a page handler changes nothing

- **WHEN** Shift+A is pressed with no `onAutoRotate` prop
- **THEN** the outline is unchanged

#### Scenario: The buttons carry their chords

- **WHEN** the toolbar is rendered
- **THEN** the Flip horizontally, Flip vertically and Auto-rotate buttons report
  `aria-keyshortcuts` Shift+H, Shift+V and Shift+A

### Requirement: The finger notch is discoverable and the printable size is one click

The tool editor's cutout dropdown MUST list a Finger notch entry with its key, and say
that a cutout can sit anywhere on the tool. The cutout parameter panel MUST offer a
printable-notch preset that sets a pill cutout to 40 × 24 mm (radius 20).

#### Scenario: The cutout menu lists the finger notch and the anywhere note

- **WHEN** the Cutout dropdown is opened
- **THEN** Pill, Rounded square, Sphere and Finger notch are buttons, a Finger notch button
  exists twice (toolbar and menu), and the note about sitting anywhere is shown

#### Scenario: The preset sets the selected pill to 40 × 24

- **WHEN** a 52 × 30 pill is selected and the Printable notch button is clicked
- **THEN** the cutout's width is 40, height 24 and radius 20

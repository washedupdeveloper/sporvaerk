## ADDED Requirements

### Requirement: A length-unit preference for readouts

The bin page MUST offer an mm / in toggle beside the Dimensions heading, remembered in localStorage (`sporvaerk.units`, default mm) and shared by every readout: the Dimensions card (Width, Depth, Height, padding and wall) and the canvas footer bin size. Millimetres keep their text (`210 mm`, `210 x 168 mm`); inches use two decimals at 25.4 mm per inch (`8.27 x 6.61 in`). Editable fields stay in millimetres.

#### Scenario: A length formats in the chosen unit

- **WHEN** 42 mm, 42.5 mm and 25.4 mm are formatted in mm, and 42 mm in inches
- **THEN** they read `42 mm`, `42.5 mm`, `25.4 mm` and `1.65 in`

#### Scenario: A bin size formats in the chosen unit

- **WHEN** 210 x 168 mm is formatted in mm and in inches
- **THEN** it reads `210 x 168 mm` and `8.27 x 6.61 in`

#### Scenario: The toggle switches and remembers

- **WHEN** the `in` button is clicked
- **THEN** it is `aria-pressed`, `mm` is not, and `sporvaerk.units` holds `in`; a fresh toggle renders on `in`

#### Scenario: A missing preference means millimetres

- **WHEN** storage is empty
- **THEN** the unit is mm and `mm` is pressed

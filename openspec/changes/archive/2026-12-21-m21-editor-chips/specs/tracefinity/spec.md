## ADDED Requirements

### Requirement: Clearance presets in the bin sidebar

The bin configurator MUST offer named clearance chips — Snug (0.5 mm), Standard (1.0 mm), Loose (2.0 mm) and Roomy (3.0 mm) — under the Clearance field, each with its millimetre value and a plain-language hint, the active chip marked `aria-pressed`, and a click writing that value into `cutout_clearance`; the numeric field stays editable and an unlisted value marks no chip.

#### Scenario: A chip writes its clearance

- **WHEN** the Loose chip is clicked
- **THEN** the config's `cutout_clearance` becomes 2.0 mm; Snug makes it 0.5 mm

#### Scenario: The matching chip is marked

- **WHEN** the clearance is 1.0, 3.0 or 1.3 mm
- **THEN** Standard, Roomy or no chip is `aria-pressed`, respectively

### Requirement: A finger-notch quick-add chip in the tool editor

The tool editor toolbar MUST offer a Finger notch button that adds a default stadium cutout — 40 x 24 mm, rotation 0 — centred on the tool outline's bounding box, selects it (the parameter panel opens on it) and switches to Select mode, in one history step; the Cutout menu's Pill entry names the 40 x 24 mm default.

#### Scenario: One click drops a notch in the middle of the tool

- **WHEN** Finger notch is clicked on a 20 x 20 mm outline
- **THEN** one stadium hole, 40 x 24 mm, is added at (10, 10) with rotation 0, and the panel shows Length 40

#### Scenario: The notch is ready to drag

- **WHEN** the notch has just been added
- **THEN** the editor is in Select mode with the notch selected, so a drag moves it

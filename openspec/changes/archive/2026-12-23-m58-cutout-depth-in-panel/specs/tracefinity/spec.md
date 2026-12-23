# Tracefinity spec delta — m58

## ADDED Requirements

### Requirement: The cutout depth sits with the cutout's typed parameters

In the bin editor a selected cutout's **Depth** field MUST be rendered in the cutout parameter
panel beside the other typed fields, not in the toolbar; it keeps the inherited value as its
placeholder, the **Default** chip, the reset control and the bin's maximum clamp.

#### Scenario: The depth is a field of the cutout panel

- **WHEN** a cutout is selected in the bin editor
- **THEN** the parameter panel shows **Depth** with the inherited default as placeholder, a
  **Default** chip and a `?` naming the default and the maximum

#### Scenario: A typed depth sets the cutout's override

- **WHEN** 17 is typed in the panel's Depth field and committed
- **THEN** the cutout's `depth_override` is 17 and its width and height are unchanged

#### Scenario: The depth clamps to the bin maximum

- **WHEN** 8 is typed with a maximum of 7.25
- **THEN** the override is 7.25

#### Scenario: A measured thickness is the inherited default

- **WHEN** the holder tool has a measured thickness of 9.5 mm
- **THEN** the panel shows **Measured 9.5 mm** and a placeholder of 9.50

#### Scenario: Reset returns the cutout to the inherited depth

- **WHEN** the cutout has an override of 15 and its reset control is clicked
- **THEN** `depth_override` becomes null

#### Scenario: The toolbar no longer holds the cutout's depth

- **WHEN** a cutout is selected
- **THEN** the toolbar shows its shape summary and **Remove cutout** but no depth spinbutton

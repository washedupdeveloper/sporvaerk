## ADDED Requirements

### Requirement: Bin footprints match the bins Tracefinity auto-sizes

The layout planner MUST size a Gridfinity bin footprint exactly as Tracefinity auto-sizes it:
`ceil((dimension + 2·bin_clearance + 2·max(wall_thickness, 2.6 mm lip inset) + 0.5) / 42)`
on each axis, minimum one cell, with the stacking lip assumed on, and MUST record the bin
clearance, wall thickness and lip flag in the layout JSON.

#### Scenario: Boundary sizes snap like Tracefinity

- **WHEN** `bin_cells` is asked for a 161 mm, 160 mm and 44 mm wide tool with bin clearance 1.0
- **THEN** the column counts are 5, 4 and 2, and 180 × 180 mm gives 5 × 5

#### Scenario: Without the stacking lip the inset is the wall only

- **WHEN** a 120 mm tool is sized with `stacking_lip` false and then true
- **THEN** the columns are 3 and 4

#### Scenario: The bin clearance is an option of its own

- **WHEN** a 161 mm tool is laid out with the default bin clearance and then with
  `--bin-clearance 0`
- **THEN** the bin takes 5 columns and then 4, while the foam pocket clearance is unchanged

#### Scenario: The JSON records the bin sizing and it validates

- **WHEN** a layout is written and checked
- **THEN** `gridfinity` holds `unit_mm 42`, `bin_clearance_mm 1.0`, `wall_thickness_mm 1.6`,
  `stacking_lip true`, and `--check` rejects a non-numeric `bin_clearance_mm`

#### Scenario: The prediction matches the live Tracefinity bin

- **WHEN** the packaged Tracefinity traces the fixture photo, saves the tool and creates a bin
  from it with default bin config
- **THEN** `bin_cells` applied to the saved tool's bounding box and the bin's own
  `bin_config` returns the same `grid_x`/`grid_y` the API reports

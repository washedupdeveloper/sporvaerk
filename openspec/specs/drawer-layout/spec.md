# drawer-layout Specification

## Purpose

Plan a measured drawer from a Tracefinity tool library: a Gridfinity bin band on 42 mm cells
along the top edge, a foam panel filling the width below it (pockets placed by outline2foam),
written as a validated `sporvaerk-layout/1` JSON and optionally the M2 cut sheet.

## Requirements

### Requirement: The flake provides a drawer layout planner

The flake SHALL provide `packages.layout` and `apps.layout`, taking a drawer `WxHxD`, a
Tracefinity tool library, optional tool selection and bin assignment, an optional foam sheet
maximum and an output path, and writing a layout JSON.

#### Scenario: Help lists the planned flags

- **WHEN** the app is run with `--help`
- **THEN** it exits 0 and the usage names `--drawer`, `--tools`, `--select`, `--bin`,
  `--sheet-max`, `--foam`, `--out`, `--sheet-out` and `--check`

#### Scenario: A 500×400×60 drawer with three tools lays out

- **WHEN** the app runs with drawer `500x400x60`, the three-tool fixture library and
  `--bin screwdriver`
- **THEN** it exits 0, the JSON has one bin (`screwdriver`, 5 columns × 1 row, cell 0,0,
  `x_mm` 0, `y_mm` 358), `bin_zone` `{rows: 1, height_mm: 42}` and a foam panel
  `500 × 358` mm with 2 pockets for `wrench` and `socket`

#### Scenario: The M2 sheet is written beside the JSON

- **WHEN** `--sheet-out DIR` is given
- **THEN** `sheet.dxf`, `sheet.svg` and `manifest.json` are written in DIR with the same
  pocket count as the layout's foam part

### Requirement: The layout JSON conforms to the documented schema

The layout document MUST carry `schema: "sporvaerk-layout/1"` and the fields documented in
`docs/usage-layout.md`, and the app MUST validate an existing document with `--check`,
exiting 0 when valid and 2 with named errors when not.

#### Scenario: A produced layout validates

- **WHEN** `--check` is run on the layout just written
- **THEN** it exits 0 and reports the bin and foam pocket counts

#### Scenario: A corrupted layout is refused by field

- **WHEN** `pocket_count` no longer matches the pocket list, `drawer` is missing, or a bin
  column range exceeds the drawer width
- **THEN** `--check` exits 2 and stderr names `pocket_count`, `drawer` or the column range

### Requirement: The foam part feeds outline2foam unchanged

The foam panel dimensions and sheet parameters recorded in the layout MUST reproduce the same
pocket count when passed to `outline2foam` with the foam tool outlines.

#### Scenario: Pocket counts agree

- **WHEN** the panel width and height, foam thickness, clearance and web from the layout are
  given to `outline2foam` with the foam tools' SVG outlines
- **THEN** `outline2foam`'s manifest lists the same number of pockets as `foam.pocket_count`

### Requirement: Impossible layouts are refused by name

The planner MUST exit non-zero, name the offending size or tool, and write no layout JSON
when the drawer cannot hold the assigned bins, the foam panel exceeds `--sheet-max`, the foam
is thicker than the drawer depth, or a named tool does not exist.

#### Scenario: Drawer too small for the bins

- **WHEN** a `500x40x60` drawer is asked to hold a screwdriver bin
- **THEN** it exits 1 with `drawer 500x40` and `screwdriver` in stderr and no JSON written

#### Scenario: Foam panel beyond the sheet maximum

- **WHEN** the panel `500 × 358` is checked against `--sheet-max 400x300`
- **THEN** it exits 1 naming `500 x 358`, `400 x 300` and `sheet-max`

#### Scenario: Foam thicker than the drawer

- **WHEN** 30 mm foam is planned for a 20 mm deep drawer
- **THEN** it exits 1 naming the foam thickness and the drawer depth

#### Scenario: Unknown tool or ambiguous library

- **WHEN** a `--bin` name is unknown, or two user libraries hold `tools.json`
- **THEN** it exits 2 naming the unknown tool with available names, or both user directories

### Requirement: The layout is deterministic and reads the library in its own forms

Two runs with the same arguments MUST write identical layout JSON, and `--tools` MUST accept
a Tracefinity data directory, its `storage/` directory, one user directory, or a `tools.json`
file.

#### Scenario: Two runs agree

- **WHEN** the same layout is written twice into different files
- **THEN** both files hold identical text

#### Scenario: Each library path form is accepted

- **WHEN** `--tools` is given a data dir, its `storage/` dir, a user dir, or its `tools.json`
- **THEN** each run exits 0 with the selected tool laid out

#### Scenario: Library selection limits the layout

- **WHEN** `--select wrench --select socket` is given with no `--bin`
- **THEN** there are no bins, `bin_zone` is null and the foam panel is the full `500 × 400`
  drawer with 2 pockets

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

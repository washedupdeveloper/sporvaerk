# outline2foam Specification

## Purpose

Turn Tracefinity tool SVG outlines into a 1:1 foam cut sheet for a measured drawer: a DXF
and SVG with a panel contour and one closed pocket per tool, offset by a fit clearance and
kept the minimum web apart, plus a JSON manifest of what was placed.

## Requirements

### Requirement: `outline2foam` turns outlines into a 1:1 drawer cut sheet

The flake SHALL provide `packages.outline2foam` and `apps.outline2foam`, taking a drawer
width, height and foam thickness, a fit clearance, a minimum web and one or more closed SVG
outlines, and writing an SVG and a DXF cut sheet in millimetres.

#### Scenario: A drawer sheet is written

- **WHEN** the app runs with a 500×400 mm drawer, 30 mm foam, 0.4 mm clearance, 5 mm web and
  three fixture outlines
- **THEN** it exits 0 and writes `sheet.dxf`, `sheet.svg` and `manifest.json`

#### Scenario: The DXF panel is the drawer size

- **WHEN** the written DXF is read back
- **THEN** the `panel` layer holds one closed rectangle whose bounding box is exactly
  500 × 400 mm and the drawing units are millimetres

### Requirement: Pockets are closed, offset and separated

Each pocket MUST be the source outline offset by the clearance and MUST be a closed
contour on the `pocket` layer, and no two pockets MUST be placed closer than the minimum
web.

#### Scenario: Clearance expands the pocket

- **WHEN** an outline whose bounding box is 100 × 40 mm is emitted with 0.4 mm clearance
- **THEN** the pocket's bounding box is 100.8 × 40.8 mm within 0.01 mm

#### Scenario: Web is respected

- **WHEN** the manifest lists the placed pockets
- **THEN** every pair of pocket bounding boxes is separated by at least the configured web,
  and every pocket lies inside the panel

### Requirement: Impossible layouts are refused by name

The app MUST exit non-zero and name the offending outline when a tool with its clearance
is larger than the drawer, or when no placement respects the web.

#### Scenario: Oversized tool

- **WHEN** a 600 mm long outline is given for a 500 × 400 mm drawer
- **THEN** the app exits non-zero and its stderr names the outline file and both dimensions

### Requirement: The sheet is reproducible

The app MUST be a pure function of its arguments: no network, no state directory, and two
runs on the same inputs MUST produce DXF files with identical entities.

#### Scenario: Two runs agree

- **WHEN** the app runs twice with the same arguments into different output directories
- **THEN** the two DXF files contain the same layer names and the same number of entities
  with identical coordinates

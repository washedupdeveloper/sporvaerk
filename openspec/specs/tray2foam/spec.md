# tray2foam Specification

## Purpose
Rebuild an outline2tray bin (a SolidCraft Gridfinity bin with traced pockets) as a 1:1
shadow-foam cut sheet: the bin's outer footprint as the panel and the bin's pockets at the
tray's positions, written as DXF, a printable SVG with the check strip, and a manifest that
records the cut depth and the base left under the pocket.

## Requirements

### Requirement: A tray's bin can be rebuilt as a 1:1 shadow-foam cut sheet

The flake SHALL provide `packages.tray2foam` and `apps.tray2foam`. Given an `outline2tray`
output directory (`--tray DIR`), an output directory and `--foam MM` thick foam, it MUST write
a shadow-foam cut sheet in the `outline2foam` format: `sheet.dxf` (layers `panel`, `pocket`,
`label`, millimetres), a printable `sheet.svg` with the check strip, and `manifest.json`. The
panel MUST be the bin's outer footprint and every pocket MUST sit at the tray's pocket position
shifted by the lip margin.

#### Scenario: A tray becomes a foam sheet

- **WHEN** `tray2foam --tray DIR --out DIR` runs on a tray built from a 100 × 40 mm outline
- **THEN** it exits 0 and writes `sheet.dxf`, `sheet.svg` and `manifest.json`
- **AND** the manifest's `drawer` equals the bin's `outer_mm`, and the pocket's bbox equals the
  tray pocket's `bbox_mm` plus `margin_mm` (within 0.001 mm)

#### Scenario: The sheet reuses the check strip and layers

- **WHEN** the written files are read back
- **THEN** `$INSUNITS` is 4, the `panel` layer is one closed rectangle of the outer size, the
  `pocket` layer has one closed polyline per tray pocket contour (rings included), and the SVG
  page height is the outer height plus the 22 mm check strip with the 100 mm and 3 in rulers

### Requirement: Depth, base and integrity are checked

`tray2foam` MUST refuse (exit 1) a `--foam` not thicker than the tray's `tool_depth_mm`, MUST
note on stderr when less than 10 mm of foam is left under the pocket, MUST refuse (exit 2) a
directory without a readable `manifest.json`, a pocket SVG missing, or a `bbox_mm` that
disagrees with its own pocket SVG by more than 0.05 mm, and MUST refuse `--out` equal to
`--tray`.

#### Scenario: Foam no thicker than the pocket is refused

- **WHEN** `--foam 12` is given for a tray whose `tool_depth_mm` is 12
- **THEN** the command exits 1 and writes no `sheet.dxf`

#### Scenario: A manifest that disagrees with its pocket SVG is refused

- **WHEN** a pocket's `bbox_mm` no longer matches `pocket-<i>.svg`
- **THEN** the command exits 2 and names the pocket

#### Scenario: A thin base is noted, not refused

- **WHEN** `--foam 15` is given for a tray whose pocket is 12 mm deep
- **THEN** it exits 0, writes the sheet with `cut.base_mm` 3.0, and stderr notes the 10 mm base

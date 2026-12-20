## ADDED Requirements

### Requirement: A scan folder carries photos in, a mesh out and a scale record

A scan SHALL live at `scans/<name>/` with input photos in `photos/`, the exported mesh in
`mesh/` and a `meta.json` whose `scale` object carries `kind` (`typed_distance` or `scale_bar`)
and a positive `mm`. `mesh-check` MUST read a scan directory's scale from that file and MUST
refuse (exit 2, naming `meta.json` and `scale`) a directory where it is missing or invalid.

#### Scenario: A scan directory with a typed distance validates

- **WHEN** `mesh-check` runs on a scan directory whose `meta.json` records `scale.kind` `typed_distance` and `scale.mm` 120
- **THEN** it exits 0, prints the mesh measurements and prints `scale: typed_distance 120 mm`

#### Scenario: A scan directory without a scale record is refused

- **WHEN** `meta.json` has no `scale` object, or no positive `scale.mm`
- **THEN** `mesh-check` exits 2 and stderr names `meta.json` and `scale`

#### Scenario: A scan directory without meta.json is refused

- **WHEN** the scan directory has a mesh but no `meta.json`
- **THEN** `mesh-check` exits 2 and stderr names `meta.json`

### Requirement: The flake provides `mesh-check`

The flake SHALL provide `packages.mesh-check` and `apps.mesh-check`; given a mesh file or a scan
directory they MUST print the triangle count, whether the mesh is watertight and the bounding box
in millimetres, reading mesh coordinates as metres (`--unit m`, RealityScan's unit after a typed
distance in metres) unless `--unit mm` is given, and `--json` MUST print one JSON object.

#### Scenario: A watertight box reports its measurements in millimetres

- **WHEN** `mesh-check --unit m` runs on a watertight 120 x 30 x 12.5 mm box exported in metres
- **THEN** it exits 0 and prints `triangles: 12`, `watertight: yes` and `bbox_mm: 120.00 x 30.00 x 12.50`

#### Scenario: An open mesh is reported as not watertight

- **WHEN** the box mesh is missing one face
- **THEN** it exits 0 and prints `watertight: no`

#### Scenario: JSON output carries the measurements

- **WHEN** `--json` is passed for a scan directory
- **THEN** stdout is one JSON object with `triangles`, `watertight`, `bbox_mm`, `vertices`, `mesh` and `scale`

### Requirement: A Windows batch drives RealityScan headless for a scan folder

`scripts/realityscan-export.cmd`, given a scan folder, resolves `RealityScan.exe` from
`REALITYSCAN_EXE` or the Epic install folders and runs it `-headless` through align, model
calculation and `-exportModel` into `mesh\model.obj`. A `\\` path MUST be staged to
`%LOCALAPPDATA%\sporvaerk\scans\<name>` with `mesh\` and `scan.rsproj` copied back and the
staging removed. `-silent` and `-stdConsole` MUST NOT be passed.

#### Scenario: The script names the headless pipeline and the staging

- **WHEN** `scripts/realityscan-export.cmd` is read
- **THEN** it contains `-headless`, `-newScene`, `-addFolder`, `-align`,
  `-selectMaximalComponent`, `-setReconstructionRegionAuto`, `-calculateNormalModel`,
  `-exportModel`, `model.obj`, `-save`, `-quit`, `photos`, `LOCALAPPDATA`, `robocopy` and `rmdir`
- **AND** it contains neither `-silent` nor `-stdConsole`

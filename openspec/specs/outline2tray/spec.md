# outline2tray Specification

## Purpose
Turn Tracefinity tool outlines into a printable, editable SolidCraft tray: a Gridfinity bin
built by the pinned Gridfinity plugin (Solid inside, stacking lip) with every buffered outline
cut --tool-depth into its top face, exported as STL and STEP with the .sc design and a JSON
manifest beside them.

## Requirements

### Requirement: An outline becomes a Gridfinity bin with the pocket cut

The flake SHALL provide `packages.outline2tray` and `apps.outline2tray`. Given one or more
Tracefinity outlines, `--tool-depth` and `--out`, it MUST build a Gridfinity bin through the
pinned Gridfinity plugin's `bin` entry (inside Solid (for custom cutouts), stacking lip on),
cut every buffered outline `--tool-depth` into the top face, and write `bin.stl`, `bin.step`,
`bin.sc`, `script.json` and `manifest.json`.

#### Scenario: A tray is built from one traced outline

- **WHEN** `outline2tray` runs on a 100 × 40 mm Tracefinity outline with `--tool-depth 12`
- **THEN** it exits 0 and writes `bin.stl`, `bin.step`, `bin.sc`, `script.json` and
  `manifest.json`
- **AND** the manifest's `bin.cells` is `[2, 3]` (100.8 × 40.8 mm buffered, rotated 90°)

#### Scenario: The exported STL is watertight and matches the bin's outer size

- **WHEN** the exported `bin.stl` is measured
- **THEN** it is watertight
- **AND** its bounding box is `42·w − 0.5` by `42·d − 0.5` mm in X and Y, centred on the
  origin, and `7·height_units + 4.1` mm tall (the stacking lip)

#### Scenario: The pocket removes the pocket area times its depth

- **WHEN** the solid bin (plugin only) and the saved `bin.sc` are evaluated
- **THEN** the volume difference is `Σ pocket area × tool_depth` millimetres cubed (within
  0.05 mm³) and the pocket loop is not mirrored

### Requirement: The bin size and height follow the outlines and the tool depth

`outline2tray` MUST pick the smallest cell rectangle whose interior (bin outer size less the
lip margin on each side) holds every buffered outline with the web kept between pockets and to
the interior edge, and MUST compute the height units as
`ceil((tool_depth + min_floor) / 7)`, at least 2 and at most the plugin's 20. `--cells WxD`
MUST force a size, and a bin that cannot hold the outlines MUST be refused (exit 1).

#### Scenario: Height units cover depth plus floor

- **WHEN** `--tool-depth 20 --min-floor 3` is given
- **THEN** the bin height is 4 units (28 mm); a depth that would need more than 20 units is
  refused

#### Scenario: A forced bin too small for the outline is refused

- **WHEN** a 200 × 80 mm outline is forced into a 1×1 bin
- **THEN** the command exits 1 and names the bin

### Requirement: The Gridfinity plugin is pinned and installed per run

The flake SHALL provide `packages.gridfinity-plugin` as a fixed-output derivation of
`tharje/gridfinity-solidcraft` v1.7.6's release zip. `outline2tray` MUST read the plugin's
approval hash (and, for a zip, the archive hash) from `solidcraft-cli`'s own plugin report,
install the plugin into a per-run plugins folder, and remove that folder afterwards; a run MUST
NOT need network access.

#### Scenario: The plugin comes from the pinned derivation

- **WHEN** `nix build .#packages.gridfinity-plugin` is evaluated
- **THEN** the output is `gridfinity-1.7.6.zip` with hash
  `sha256-20kqiYmoyNls+voKZr5HlTQeDgUw+qjZYKlui9wr88w=`
- **AND** `solidcraft-cli plugin check` accepts it with approval hash
  `5b443927c444e67e23e91bd9c7456c3a3593959dff610a8d1495a09788f25e87`

#### Scenario: Missing plugin input is a usage error

- **WHEN** neither `--plugin` nor `OUTLINE2TRAY_PLUGIN` is given
- **THEN** the command exits 2 and names the environment variable

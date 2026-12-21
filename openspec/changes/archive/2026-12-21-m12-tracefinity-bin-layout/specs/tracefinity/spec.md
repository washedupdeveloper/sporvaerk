## ADDED Requirements

### Requirement: Rotating a tool snaps to quarter turns and shows the angle

Rotating a placed tool in the bin editor MUST snap the angle to the nearest quarter turn
(0°, 90°, 180°, 270°) when the drag is within 7° of it, and MUST show the current angle in
degrees while the drag is in progress. Holding Shift MUST allow a free angle.

#### Scenario: The live angle is shown while rotating

- **WHEN** a tool in the bin editor is dragged by a corner rotate handle
- **THEN** the canvas shows the current rotation in whole degrees (e.g. `90°`) for the
  duration of the drag

#### Scenario: The angle locks onto 0/90/180/270

- **WHEN** the dragged rotation comes within 7° of a multiple of 90°
- **THEN** the rotation used is that multiple of 90°; outside the window the dragged angle is
  kept, and with Shift held no snapping is applied

### Requirement: The selected tool shows its rotation and steps in quarter turns

The bin editor toolbar MUST show the selected tool's rotation in whole degrees and MUST offer
±90° buttons that rotate its points, finger holes and interior rings about the vertex
centroid, with `rotation` normalised into [0, 360).

#### Scenario: The rotate buttons step in quarter turns

- **WHEN** the rotate-clockwise or rotate-counter-clockwise button is pressed for the
  selected tool
- **THEN** the tool turns by +90° or −90° and the toolbar readout shows the new angle

### Requirement: The tool editor polygon rotation snaps too

The tool editor's polygon rotate handle MUST snap the turn to the nearest quarter turn when
within 7° (Shift for free) and MUST show the turn in degrees while dragging.

#### Scenario: Polygon rotation readout

- **WHEN** the polygon rotate handle is dragged
- **THEN** a degree readout shows the snapped turn, and releasing commits the snapped angle

### Requirement: A bin can be nested with a parametric padding

Tracefinity MUST accept a bin-level `nest_padding` in millimetres (0 to 20, default 0),
include it in auto-sized grids, and expose `POST /api/bins/{id}/nest`, which repacks the
placed tools in quarter-turn rotations into the smallest grid that keeps the padding.

#### Scenario: Nest packs the tools and shrinks the bin

- **WHEN** `POST /api/bins/{id}/nest` is called with `{"padding": 2}`
- **THEN** the placed tools have quarter-turn rotations, the pockets (outline grown by
  `cutout_clearance`) are at least 2 mm apart and at least `inset + 2` mm from the bin
  walls, `grid_x/grid_y` is the minimal grid for that group, and `nest_padding` is 2

#### Scenario: Nesting is deterministic and survives a reload

- **WHEN** the same bin is nested again with the same padding, and then read back
- **THEN** the placements are identical (drift below 1e-6 mm) on the repeat call and on
  `GET /api/bins/{id}`

#### Scenario: A bin with no tools is refused

- **WHEN** `POST /api/bins/{id}/nest` is called on a bin without placed tools
- **THEN** the API answers `400` with `bin has no tools placed`

### Requirement: The bin editor sidebar offers the padding and Nest tools

The bin editor sidebar MUST offer a **Padding** slider bound to `nest_padding` and a **Nest
tools** button that calls the nest endpoint, and the auto-size margin MUST grow by twice the
padding.

#### Scenario: Padding is a bin option in the sidebar

- **WHEN** the bin editor loads
- **THEN** the sidebar shows a Padding slider (0–10 mm, 0.5 mm steps), the grid auto-size
  margin includes `2 × padding`, and a Nest tools button sits under it

## MODIFIED Requirements

### Requirement: A bin can be nested with a parametric padding

Tracefinity MUST accept a bin-level `nest_padding` (mm, 0–20, default 0), include it in
auto-sized grids, and expose `POST /api/bins/{id}/nest`. Nesting MUST pack the cut pockets
in quarter turns into the smallest grid that keeps the padding as a rib: pockets at least
`nest_padding` apart and `nest_padding` from the inner wall, never doubled between tools.

#### Scenario: Nest packs the tools and shrinks the bin

- **WHEN** `POST /api/bins/{id}/nest` is called with `{"padding": 2}`
- **THEN** the placed tools have quarter-turn rotations, the pockets (outline grown by
  `cutout_clearance`) are at least 2 mm apart and at least `inset + 2` mm from the bin
  walls, `grid_x/grid_y` is the minimal grid for that group, and `nest_padding` is 2

#### Scenario: Padding is the rib between the cut pockets

- **WHEN** `POST /api/bins/{id}/nest` is called with `{"padding": 2}`
- **THEN** the cut pockets the generator would produce are at least 2 mm apart and at most
  3 mm apart (the rib is the padding, not twice it), and each pocket is at least
  `inset + 2` mm from the bin edge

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

## ADDED Requirements

### Requirement: The padding is enforced while editing

The bin editor MUST enforce the padding on hand placement, not only in Nest. It MUST draw
each tool's pocket band, keep-out halo and the boundary an outline may not cross, stop a
drag at the padding limit, warn about any gap that breaks the padding, and re-nest once
when a padding or clearance change breaks it.

#### Scenario: A drag stops at the padding

- **WHEN** a tool is dragged toward another tool or toward a bin wall
- **THEN** the drag stops when the pocket gap reaches `nest_padding` (or the pocket reaches
  `inset + nest_padding` from the wall) instead of overlapping

#### Scenario: A broken padding is flagged

- **WHEN** the layout has a pocket gap or wall margin below the padding (e.g. after raising
  the Padding or Clearance slider, or loading a bin saved that way)
- **THEN** the canvas shows a warning naming the gap and its required value, and a change of
  the Padding or Clearance slider re-packs the bin once

## ADDED Requirements

### Requirement: A bin can be optimised to the smallest container

Tracefinity MUST expose `POST /api/bins/{id}/optimise` (optional `padding`, `orientation` `wide`|`tall`) and a sidebar **Optimise layout** button with a Wide/Tall choice. It MUST pack the cut pockets in quarter turns into the smallest grid (fewest cells, then smaller perimeter) that keeps the padding rib, the wall margin, the clearance and the grid limits, as a container at least as wide as tall (`wide`) or at least as tall as wide (`tall`).

#### Scenario: Optimise shrinks the bin beyond the nest layout

- **WHEN** `POST /api/bins/{id}/optimise` is called with `{"padding": 0, "orientation": "wide"}` on three tools the greedy nest leaves in a 4x4 grid
- **THEN** the answer is a 5x3 grid (15 cells), the placements are at quarter turns, the pockets keep the padding between them and from the wall, and the grid is smaller than Nest's

#### Scenario: Wide and tall choose the shape without costing cells

- **WHEN** the same bin is optimised with `orientation` `wide` and then with `tall`
- **THEN** the wide grid has `grid_x >= grid_y`, the tall grid has `grid_y >= grid_x`, and both hold the tools in the same number of cells

#### Scenario: Optimise keeps the padding, clearance and grid limits in force

- **WHEN** `POST /api/bins/{id}/optimise` is called with `{"padding": 2}` at the bin's clearance of 1 mm
- **THEN** the pockets are at least 2 mm apart and at least `inset + 2` mm from the bin walls, `nest_padding` is 2, and a second identical call returns the same placements

#### Scenario: A bin with no tools is refused

- **WHEN** `POST /api/bins/{id}/optimise` is called on a bin without placed tools
- **THEN** the API answers `400` with `bin has no tools placed`

#### Scenario: The sidebar offers the optimise layout with a wide or tall choice

- **WHEN** the bin editor loads
- **THEN** the sidebar shows a Wide/Tall choice and an Optimise layout button under Nest tools, and pressing it calls the optimise endpoint with the chosen shape and the current padding

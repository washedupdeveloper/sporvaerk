## MODIFIED Requirements

### Requirement: The bin editor sidebar offers the padding and Nest tools

The bin editor sidebar MUST offer a **Padding** slider bound to `nest_padding` and a **Nest
tools** button that calls the nest endpoint. Auto-size MUST size the grid to the far extents
of the placed tools plus the wall margin `inset + clearance + padding`, and adding a tool
MUST keep `2 × (inset + clearance + padding) + 0.5` around it.

#### Scenario: Padding is a bin option in the sidebar

- **WHEN** the bin editor loads
- **THEN** the sidebar shows a Padding slider (0–10 mm, 0.5 mm steps), a Nest tools button
  sits under it, and auto-size takes the padding into account when it sizes the grid

## ADDED Requirements

### Requirement: Auto-size resizes the grid and never moves the tools

With auto-size on, the bin editor MUST resize the grid around the placed tools and MUST NOT
move them: releasing a drag leaves the dragged tool at the dropped position and every other
tool where it was, whether or not the grid size changed.

#### Scenario: A tool released against the padding boundary stays there

- **WHEN** a tool is dragged until its outline touches the padding boundary and released,
  with auto-size on
- **THEN** the tool is saved at the dropped coordinates, the grid keeps its size, and the
  other placed tools keep their coordinates

#### Scenario: Moving one tool does not move the others

- **WHEN** one tool is dragged to a new position and released, with auto-size on
- **THEN** every other placed tool keeps its exact coordinates and the grid is the smallest
  one that holds the layout's far extents plus the wall margin

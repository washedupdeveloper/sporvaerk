## ADDED Requirements

### Requirement: A cutout is its own body in the bin editor

In the bin editor every finger hole MUST be selectable and draggable on its own: pressing a cutout selects it, and dragging moves that cutout (its centre, snapped to the grid when Snap is on) without moving the tool outline or any other cutout. The selected cutout's depth override field and its Remove cutout button act on it alone, removing only that cutout from its tool.

#### Scenario: Dragging one cutout leaves the tool and the other cutouts alone

- **WHEN** the cutout h1 at (60, 40) is pressed and dragged to (70, 45) while a second cutout h2 sits at (90, 50)
- **THEN** h1 ends at (70, 45), h2 stays at (90, 50) and the tool's outline points are unchanged

#### Scenario: Removing a cutout leaves the tool

- **WHEN** a cutout is selected and Remove cutout is clicked
- **THEN** only that cutout is dropped from the tool's finger holes and the tool stays

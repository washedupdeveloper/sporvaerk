# Tracefinity spec delta — m44

## MODIFIED Requirements

### Requirement: A cutout is its own body in the bin editor

In the bin editor every finger hole MUST be selectable and draggable on its own: pressing a cutout selects it, and dragging moves that cutout (its centre, snapped to the grid when Snap is on) without moving the tool outline or any other cutout. The selected cutout's depth override field and its Remove cutout button act on it alone, removing only that cutout from its tool.

#### Scenario: Dragging one cutout leaves the tool and the other cutouts alone

- **WHEN** the cutout h1 at (60, 40) is pressed and dragged to (70, 45) while a second cutout h2 sits at (90, 50)
- **THEN** h1 ends at (70, 45), h2 stays at (90, 50) and the tool's outline points are unchanged

#### Scenario: Removing a cutout leaves the tool

- **WHEN** a cutout is selected and Remove cutout is clicked
- **THEN** only that cutout is dropped from the tool's finger holes and the tool stays

## ADDED Requirements

### Requirement: A cutout stays selected after the press that selected it

A press on a cutout in the bin editor MUST leave it selected after the pointer is released: the `click` the browser dispatches on the canvas after a gesture MUST NOT clear the selection the press just made. A click on the empty canvas MUST still clear the selection.

#### Scenario: A press on a cutout keeps it selected after release

- **WHEN** a cutout is pressed and the pointer is released without moving — the browser then fires `click` on the canvas
- **THEN** the cutout is still selected: its resize grips and its rotate handle are shown

#### Scenario: A dragged cutout stays selected after release

- **WHEN** a cutout is pressed, dragged 10 mm and released, and the browser fires `click` on the canvas
- **THEN** the cutout is still selected and its handles remain

#### Scenario: A click on the empty canvas still deselects

- **WHEN** a cutout is selected and the background is pressed and released without touching a cutout
- **THEN** the selection is cleared and the handles are gone

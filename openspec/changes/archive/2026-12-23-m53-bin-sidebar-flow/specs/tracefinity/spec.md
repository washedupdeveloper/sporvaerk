# Tracefinity spec delta — m53

## ADDED Requirements

### Requirement: The bin page's sidebar collapses and the screen decides the layout

The bin editor page MUST show its settings sidebar 280 px wide by default and MUST collapse
it to a 36 px rail from a toggle (remembering the choice in `localStorage`). On a narrow
screen the canvas and the 3D preview MUST stack vertically; page height MUST use `dvh`.

#### Scenario: Collapsing to a rail hides the settings and is remembered

- **WHEN** the Collapse sidebar button is clicked
- **THEN** the sidebar reads `data-state=collapsed`, carries `w-9`, the Dimensions card is
  gone, the button is now Expand sidebar, and `sporvaerk:bin-sidebar` is `collapsed`

#### Scenario: A collapsed sidebar stays collapsed on the next visit

- **WHEN** the page is rendered with `sporvaerk:bin-sidebar` set to `collapsed`
- **THEN** the sidebar starts collapsed and the Expand sidebar button is offered

#### Scenario: Canvas and preview stack on a narrow screen

- **WHEN** the page is rendered
- **THEN** the canvas's container is a `flex-col` that becomes `lg:flex-row`

### Requirement: The flow strip names the next action

The flow strip MUST spell out the single next action beside the step list: "Add a tool from
the library" when nothing is placed, "Arrange the layout — the 3D preview follows" while the
preview is pending, "Saving the layout…" while the export is not ready, and "Export the bin"
once it is.

#### Scenario: The next action is shown for each state

- **WHEN** the strip renders with nothing placed, tools placed but no STL, or a ready STL
- **THEN** the `flow-next` element reads "Next: Add a tool from the library", "Next: Arrange
  the layout — the 3D preview follows", or "Next: Export the bin"

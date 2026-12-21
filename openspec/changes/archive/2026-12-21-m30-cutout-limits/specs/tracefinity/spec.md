## ADDED Requirements

### Requirement: A cutout respects the wall keep-out and the padding

A cutout dragged in the bin editor MUST stop at the same limits as a tool outline: its footprint keeps the wall margin (interior inset + clearance + padding) on every side and the outline gap (2 x clearance + padding) to every other tool, never to its own tool's outline. A tool drag, moving outline and cutouts together, stops when the outline or any of its cutouts reaches a limit first. A cutout that already breaks a limit is left free to move out.

#### Scenario: The cutout stops at the wall keep-out

- **WHEN** the cutout (44 mm foot) is dragged 90 mm left of x = 30 in a 126 mm bin with a 6.6 mm wall margin
- **THEN** it stops at x = 28.6 (half the footprint plus the margin)

#### Scenario: The cutout keeps the padding gap to another tool

- **WHEN** it is dragged right toward a tool whose outline starts at x = 100, with a 5 mm outline gap
- **THEN** it stops at x = 73 (22 mm half-foot + 5 mm gap + 100)

#### Scenario: Its own tool is not a limit

- **WHEN** the cutout is dragged across its own tool's outline (30, 30 to 30, 40)
- **THEN** it lands at (30, 40)

#### Scenario: A tool drag stops when its cutout reaches the wall first

- **WHEN** that tool is dragged 200 mm left
- **THEN** the drag stops with the outline at x = 8.6 and the cutout at x = 28.6, not the outline at 6.6

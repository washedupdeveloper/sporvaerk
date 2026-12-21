## ADDED Requirements

### Requirement: A selected cutout can be resized and rotated in the bin editor

A selected cutout in the bin editor MUST show resize grips — four corners for the rectangular family, one edge grip for a circle or square — and a rotate handle (rectangular family and square). A corner drag resizes it with the opposite corner pinned; the rotate handle turns it with the 7 degree quarter-turn magnet (Shift frees the turn). The resize stops where the footprint meets the wall keep-out or another tool's padding, and a turn that would cross a limit is not applied.

#### Scenario: The rotate handle turns the cutout

- **WHEN** the rotate handle is dragged from above the centre to level with it
- **THEN** the cutout's rotation is 90 degrees and its centre is unchanged

#### Scenario: A corner grip resizes with the opposite corner pinned

- **WHEN** the bottom-right grip at (52, 53) is dragged to (62, 63)
- **THEN** the cutout is 54 x 36 at (35, 45) — the top-left corner (8, 27) stays put

#### Scenario: The resize stops at another tool's padding

- **WHEN** that grip is dragged 148 mm right towards a tool starting at x = 100
- **THEN** the right edge stops at 95 (100 - 5 gap): width 87, centre x 51.5

#### Scenario: A turn across the wall is not applied

- **WHEN** a 44 x 26 cutout at (30, 20) is turned to 90 degrees, which would span y = -2..42
- **THEN** its rotation stays 0

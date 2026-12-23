# Tracefinity spec delta — m51

## ADDED Requirements

### Requirement: The arrow keys nudge the selected item

In the bin editor the arrow keys MUST move the selected item one millimetre (ten with
Shift) — the whole tool with its cutouts and interior rings, the selected cutout alone, or
the selected label — through the same wall keep-out and padding gap the drag meets. Each
nudge MUST go through the change handlers (one undo step), do nothing when nothing is
selected, and be listed in the `?` shortcut list.

#### Scenario: The selected tool nudges 1 mm with its cutout

- **WHEN** ArrowRight is pressed with a tool at x 10..50 and its cutout at (30, 30)
- **THEN** the outline is at x 11..51 and the cutout at (31, 30)

#### Scenario: Shift nudges 10 mm

- **WHEN** Shift+ArrowLeft is pressed with a centred 40 mm tool at x 40..80
- **THEN** the outline is at x 30..70

#### Scenario: A nudge into the wall stops at the keep-out

- **WHEN** Shift+ArrowRight is pressed with an outline at x 70..118 in a 126 mm bin (wall
  margin 6.6 mm)
- **THEN** the outline's right edge stops at 119.4 mm

#### Scenario: A nudge stops at the padding gap

- **WHEN** a body whose gap to the next tool is exactly the padding limit is nudged towards it
- **THEN** it does not move

#### Scenario: A tool that already breaks the padding still moves freely

- **WHEN** a body that violates the padding is nudged
- **THEN** the full step is applied

#### Scenario: A cutout that already sticks out is pulled back to the wall keep-out

- **WHEN** a cutout spanning past the wall is nudged further out
- **THEN** the applied offset puts its edge on the wall margin instead

#### Scenario: Nudging a cutout moves only the cutout

- **WHEN** ArrowDown is pressed with a cutout selected
- **THEN** only that cutout moves (y 30 → 31) and the tool outline is unchanged

#### Scenario: A label nudges freely

- **WHEN** ArrowRight is pressed with a label selected
- **THEN** the label moves to x + 1

#### Scenario: Nothing selected, nothing nudged

- **WHEN** an arrow key is pressed with nothing selected
- **THEN** the change handlers are not called

#### Scenario: The shortcut list names the arrow keys

- **WHEN** `?` opens the shortcut list
- **THEN** it lists "Nudge right" and "Nudge down" with their Shift steps

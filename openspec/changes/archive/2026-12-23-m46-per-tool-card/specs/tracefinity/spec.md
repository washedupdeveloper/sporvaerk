# Tracefinity spec delta — m46

## ADDED Requirements

### Requirement: The bin editor lists each placed tool on a card

The bin editor sidebar MUST show one row per placed tool with a thumbnail of its placed
outline, its name and its pocket-depth field (Default chip and reset arrow, or the measured
thickness). Each row MUST offer Duplicate and Delete: Duplicate places a copy beside the
source at the padding gap with a fresh placement id, and Delete removes that tool alone.
Both MUST go through the same change path as a canvas edit, so undo, the save and the STL
regeneration follow.

#### Scenario: The row shows a thumbnail of the tool

- **WHEN** a placed tool is listed on the card
- **THEN** its row holds a thumbnail SVG drawn from its placed outline

#### Scenario: Duplicate places a copy beside the tool

- **WHEN** Duplicate is clicked for a 40 mm-wide tool in a 126 x 84 mm bin at padding 3,
  clearance 1 (a 5 mm outline gap), with room to its right
- **THEN** the copy's outline starts 5 mm right of the source's right edge and ends inside
  the wall keep-out, with a fresh placed id and the source's rotation and depth override

#### Scenario: Duplicate takes another direction when the right side is full

- **WHEN** Duplicate is clicked for a tool flush against the right wall
- **THEN** the copy lands in the first direction that holds it with the gap to the source and
  the wall keep-out, not past the wall

#### Scenario: Delete removes only that tool

- **WHEN** Delete is clicked for one of two placed tools
- **THEN** the bin holds the other tool and the deleted one is gone, and the delete is saved

#### Scenario: A measured tool reads Measured on the card

- **WHEN** the placed tool carries a measured thickness and no depth override
- **THEN** the row's depth field reads Measured <n> mm

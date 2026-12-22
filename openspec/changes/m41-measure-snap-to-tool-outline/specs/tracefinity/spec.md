# Tracefinity spec delta — m41

## ADDED Requirements

### Requirement: The measure pair snaps to the tool outline

In Measure mode a dragged reference handle MUST snap to the tool's outer edge when it comes
within 14 screen pixels of it, and the edge MUST be drawn over the photo as a dotted
silhouette. A handle dropped farther away MUST keep the pointer position. The edge is the
photo's backdrop flood-filled from its border and the rim of what remains.

#### Scenario: A handle near the tool's edge snaps onto it

- **WHEN** a reference handle is dragged to a point 4 px from the tool's rim at (40, 20) in the photo
- **THEN** the handle lands on (40, 20) and the pair records that point

#### Scenario: A handle dropped away from the tool keeps its position

- **WHEN** a reference handle is dragged to a point 40 px from every rim point
- **THEN** the handle takes the pointer position unchanged

#### Scenario: The outline is visible and read from the photo

- **WHEN** the Measure editor opens on a photo with a tool on a plain backdrop
- **THEN** the dotted outline is drawn over the photo and its points lie on the tool's edge, not in the backdrop

#### Scenario: A photo with no tool has no outline and no snap

- **WHEN** the photo is a single flat colour, or its foreground covers more than 60 % of the frame
- **THEN** no outline is found or drawn and a drag keeps the pointer position

#### Scenario: The same snap applies in the thickness dialog

- **WHEN** the thickness dialog's reference or thickness handles are dragged within reach of the tool's rim
- **THEN** they snap to the rim there too, because both dialogs render the same reference editor

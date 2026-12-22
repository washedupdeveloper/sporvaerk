# Tracefinity spec delta — m43

## MODIFIED Requirements

### Requirement: The measure pair snaps to the tool outline

In Measure mode a dragged reference handle MUST snap to the tool's outer edge within 14
screen pixels, and the tool's axis MUST be drawn over the photo as one straight dashed guide
from its back to its tip (the edge itself is a snap target, not a drawing). The tool's tip and
back MUST be snap targets of their own within 24 screen pixels and MUST win over the rim and over
the Shift constraint. Holding Shift MUST constrain the drag to 45 degree rays from the other
handle.

#### Scenario: A handle near the tool's edge snaps onto it

- **WHEN** a reference handle is dragged to a point 2 px from a tool rim point at (160, 100) in the photo
- **THEN** the handle lands on (160, 100) and the pair records that point

#### Scenario: A handle dropped away from the tool keeps its position

- **WHEN** a reference handle is dragged to a point 60 px from the rim and 80 px from both ends
- **THEN** the handle takes the pointer position unchanged

#### Scenario: The outline is visible and read from the photo

- **WHEN** the Measure editor opens on a photo with a tool on a plain backdrop
- **THEN** one straight dashed axis guide joins the tip marker and the back marker over the photo, no dotted rim is drawn, and the outline points lie on the tool's edge, not in the backdrop

#### Scenario: A photo with no tool has no outline and no snap

- **WHEN** the photo is a single flat colour, or its foreground covers more than 60 % of the frame
- **THEN** no outline is found or drawn and a drag keeps the pointer position

#### Scenario: The same snap applies in the thickness dialog

- **WHEN** the thickness dialog's reference or thickness handles are dragged within reach of the tool's rim
- **THEN** they snap to the rim there too, because both dialogs render the same reference editor

#### Scenario: A handle near the tool tip snaps onto it

- **WHEN** a reference handle is dragged to a point 5.7 px from the tip at (100, 180)
- **THEN** the handle lands on the tip, inside the 24 px tip reach, rather than on the nearest rim point

#### Scenario: Holding Shift constrains the drag to a 45 degree ray

- **WHEN** a reference handle is dragged to (100, 102) with Shift held while the other handle is at (130, 100)
- **THEN** the handle lands on the horizontal ray at (100, 100), the projection of the drag

### Requirement: The tool's tip and back follow its long axis

The tool's tip and back MUST be the two points where its long axis (the long side of the rim's
minimum-area bounding rectangle) meets the tool's centre line across that axis, so the two points
are one straight line and their span is the tool's full length. Each MUST be drawn as a crosshair
marker. Fewer than three rim points MUST yield no tip or back.

#### Scenario: The ends are flush with the axis extremes on the centre line

- **WHEN** the rim is a 100 x 40 px rectangle, or any rim thicker at one end than the other (a 60 px handle end, a 10 px jaw end)
- **THEN** the back is at x 0 and the tip at x 100, both at the same height on the axis centre line, so the line cannot tilt, and the span is 100 px

#### Scenario: A diagonal tool's edge detection follows the diagonal

- **WHEN** the rim is a 100 x 10 px bar rotated 30 degrees
- **THEN** the tip and back are the centres of its two end faces, not the bounding-box corners

#### Scenario: Too few rim points yields nothing

- **WHEN** the outline has fewer than three points
- **THEN** there is no tip or back and no marker is drawn

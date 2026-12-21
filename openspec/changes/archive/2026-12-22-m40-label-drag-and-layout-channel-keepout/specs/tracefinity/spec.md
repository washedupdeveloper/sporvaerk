# Tracefinity spec delta — m40

## MODIFIED Requirements

### Requirement: A finger channel stays inside the bin

A bin-level finger channel MUST be held inside the bin wall like a tool cutout in every state -- including after Nest or Optimise shrinks the grid under it -- MUST count towards the auto-size grid, and MUST be clipped to the bin interior when cut, whether or not the bin holds tools.

#### Scenario: A channel that already sticks out is dragged back in

- **WHEN** a channel sits past the wall margin and is dragged further out
- **THEN** it stops at the wall margin (drag delta clamped), and dragging inward moves it freely

#### Scenario: A channel is held off the top wall

- **WHEN** a channel is dragged upward past the wall
- **THEN** its centre stops at wall margin + half height

#### Scenario: Auto-size holds the channels

- **WHEN** a channel reaches further than every tool
- **THEN** the layout extent is the channel's footprint far edge

#### Scenario: The channel cutter is clipped to the interior

- **WHEN** a channel spans past the wall of a 3x2 bin
- **THEN** its cutter stops at the interior half-width and the generated bin loses exactly the clipped area times the cut depth

#### Scenario: Nest and Optimise pull the channel inside the new grid

- **WHEN** a 60 x 26 mm channel sits at x = 180 in a 6 x 4 bin and `POST /api/bins/{id}/nest` or `/optimise` packs the tools into a 5 x 4 grid at 10 mm padding (clearance 1, inset 2.6)
- **THEN** the channel centre becomes x = 166.4 (210 - 13.6 - 30) and its footprint keeps the 13.6 mm wall keep-out on every side

#### Scenario: A channel that already fits the keep-out is left where it is

- **WHEN** the channel's footprint is already inside the wall keep-out of the new grid
- **THEN** its coordinates are unchanged by the layout

## ADDED Requirements

### Requirement: A text label drags freely across the bin

A text label on the bin editor MUST follow the pointer anywhere inside a drag, crossing tool outlines in either direction; the drag MUST NOT be refused because it changes the zone its anchor is in. Its height MUST be resolved when the bin is generated from where the anchor lands: the pocket floor inside a cutout, the bin surface otherwise.

#### Scenario: A label left over a tool outline after Optimise layout can be dragged out

- **WHEN** Optimise layout or Nest tools leaves a label anchor inside a tool outline and the label is dragged to a point outside every outline
- **THEN** the label takes the dropped coordinates

#### Scenario: A label drags from the bin surface into a cutout in one move

- **WHEN** a label outside every tool outline is dragged so its anchor ends inside a tool outline
- **THEN** the label takes that position as well

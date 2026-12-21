## ADDED Requirements

### Requirement: Text labels rotate with the same ability as tools and cutouts

A text label on the bin view MUST rotate by the shared rule: a corner handle drag snaps within 7° of a quarter turn unless Shift is held, the angle wraps into [0, 360), a degree readout shows while dragging, and the toolbar offers a readout with ±90° steps.

#### Scenario: The label magnet locks on the quarter turn

- **WHEN** a selected label is rotated by a drag to 4° short of a quarter turn
- **THEN** its rotation becomes 270° and the readout badge shows 270° while the handle is held

#### Scenario: Shift frees the label rotation

- **WHEN** the same drag is made with Shift held
- **THEN** the label takes the raw angle (274°), wrapped into [0, 360)

#### Scenario: The toolbar steps and reads out a label rotation

- **WHEN** a label at 180° is selected and the clockwise step is pressed
- **THEN** the toolbar shows 180° and asks for 270°

### Requirement: A finger channel stays inside the bin

A bin-level finger channel MUST be held inside the bin wall like a tool cutout in every state, MUST count towards the auto-size grid, and MUST be clipped to the bin interior when cut, whether or not the bin holds tools.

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

- **WHEN** a channel spans past the wall of a 3×2 bin
- **THEN** its cutter stops at the interior half-width and the generated bin loses exactly the clipped area times the cut depth

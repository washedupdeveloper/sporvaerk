## ADDED Requirements

### Requirement: A channel's top edge is chamfered like the pockets

With `cutout_chamfer` above 0 a finger channel MUST get the same top-edge chamfer as a finger hole: the chamfer ring follows the channel footprint and is clamped to the channel's own depth minus 1 mm.

#### Scenario: The channel gets a chamfer ring at the wall top

- **WHEN** cutout_chamfer is 2 mm and a 60 x 26 mm stadium channel is cut with depth 12 mm at wall top 30 mm
- **THEN** the chamfer cutter spans 64 x 30 mm at the wall top and z 28..30.01 mm

#### Scenario: A shallow channel clamps its chamfer

- **WHEN** the channel's depth override is 4 mm and cutout_chamfer is 5 mm
- **THEN** the override resolves to the 5 mm minimum pocket and the chamfer is 4 mm deep (depth - 1 mm), 68 mm wide at the wall top

#### Scenario: A generated bin removes the channel's chamfer ring

- **WHEN** the same 2 x 2 bin with one pocket and one channel is generated with and without cutout_chamfer 2 mm
- **THEN** the chamfered bin is smaller by the tool pocket's chamfer plus more than 50 mm3 for the channel

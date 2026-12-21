## ADDED Requirements

### Requirement: A finger channel is a bin-level slot across several tools

A bin MUST hold finger channels: pill slots stored on the bin in bin-space millimetres, cut into the STL at the bin's cutout depth (or the channel's depth override) and owned by no tool. In the bin editor the Channel button adds a 60 x 26 mm stadium at the bin centre; a channel is selected, dragged — clamped like a tool outline to the wall margin and every tool's padding gap — resized and rotated with the same handles as a cutout; Remove cutout drops only the channel.

#### Scenario: The Channel button adds a 60 x 26 mm slot at the bin centre

- **WHEN** Channel is clicked in a 126 x 84 mm bin
- **THEN** one channel is added at (63, 42), 60 x 26 mm, rotation 0, shape stadium

#### Scenario: Dragging the channel stops at the wall margin

- **WHEN** the channel at (85, 40) is dragged 35 mm right
- **THEN** it stops at x = 89.4 (126 - 6.6 margin - 30 half-length); no tool moves

#### Scenario: Remove cutout drops only the channel

- **WHEN** a channel is selected and Remove cutout is clicked
- **THEN** the channel list is empty and the placed tools are untouched

#### Scenario: The channel is cut at the cutout depth in bin space

- **WHEN** a stadium channel is generated with cutout depth 12 mm, offset (-63, -42), channel at (42, 21)
- **THEN** the cutter holds a 60 x 26 mm stadium centred at (-21, 21) with z from 18 to 30.01 mm

#### Scenario: A channel's depth override cuts shallower

- **WHEN** the channel carries depth_override 6 mm
- **THEN** its cutter spans 6 mm from the wall top

#### Scenario: The bin schema and requests carry the channels

- **WHEN** a BinModel, BinUpdateRequest and GenerateRequest hold a channel
- **THEN** the channel round-trips through model_dump and each schema

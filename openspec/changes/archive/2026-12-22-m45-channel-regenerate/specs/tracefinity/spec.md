# Tracefinity spec delta — m45

## ADDED Requirements

### Requirement: A channel edit regenerates the bin

Any change to a bin's finger channels MUST regenerate the STL, so the 3D preview and every
export follow the edit with no other edit needed. The generation key MUST include the
channels, so the dedupe cannot skip the rebuild.

#### Scenario: Adding a channel regenerates the STL

- **WHEN** the Channel button adds a slot in the bin editor
- **THEN** after the debounce `generateBinStl` has been called

#### Scenario: Dragging a channel regenerates the STL

- **WHEN** a channel is dragged 7 mm right
- **THEN** after the debounce `generateBinStl` has been called

#### Scenario: Removing the last channel regenerates the STL

- **WHEN** the bin's last channel is removed with Remove cutout
- **THEN** after the debounce `generateBinStl` has been called

## ADDED Requirements

### Requirement: The depth override shows its default and a reset

The bin editor's depth field (selected tool and selected hole) MUST show a `Default` chip when `depth_override` is null and a reset-arrow button labelled `Reset depth to the bin default (<mm> mm)` once it is set. The placeholder keeps showing the inherited depth, the title names it in millimetres, and the reset writes null.

#### Scenario: The inherited depth is marked Default

- **WHEN** the selected tool has no `depth_override`
- **THEN** the field shows the `Default` chip, no reset button and the inherited depth as its placeholder

#### Scenario: An override offers a reset

- **WHEN** the tool's depth is overridden and the reset button is clicked
- **THEN** `onSetCutoutDepthOverride` is called with the tool id and null, and the chip returns

### Requirement: A per-tool depth card in the bin sidebar

The bin sidebar MUST list every placed tool with its name and the same depth control — the Default chip while inherited, the reset arrow once overridden — using the bin's cutout depth and the current maximum. Typing a value commits that tool's `depth_override`; an empty bin says `No tools placed yet.`

#### Scenario: Two tools, one inherited and one overridden

- **WHEN** one placed tool has no override and another has 12 mm
- **THEN** the first shows `Default` with placeholder 20.00 and an empty field, the second shows 12 with a reset arrow

#### Scenario: A depth typed on the card is committed

- **WHEN** 14 is typed into a tool's field and the field blurs
- **THEN** the card reports the override of 14 mm for that placed tool

#### Scenario: Resetting from the card

- **WHEN** the reset arrow of an overridden tool is clicked
- **THEN** the card reports a null override for that tool

#### Scenario: No tools placed

- **WHEN** the bin has no tools
- **THEN** the card reads `No tools placed yet.`

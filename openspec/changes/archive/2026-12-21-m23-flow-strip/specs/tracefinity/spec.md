## ADDED Requirements

### Requirement: A flow strip shows where the bin is in the flow

The bin editor MUST show a strip reading Tools › Layout › 3D › Export with each step done, current (`aria-current="step"`) or pending: Tools current until a tool is placed then done; Layout pending until then, current until the STL exists then done; 3D pending until the STL exists then done; Export current once the STL exists and exports are available. It is a reading of the state, not a gate.

#### Scenario: An empty bin points at Tools

- **WHEN** no tool is placed and nothing is generated
- **THEN** Tools is current; Layout, 3D and Export are pending

#### Scenario: A placed tool points at Layout while generating

- **WHEN** two tools are placed and the STL does not exist yet
- **THEN** Tools is done, Layout is current, 3D and Export pending

#### Scenario: A generated bin points at Export

- **WHEN** the STL exists and exports are available
- **THEN** Tools, Layout and 3D are done and Export is current

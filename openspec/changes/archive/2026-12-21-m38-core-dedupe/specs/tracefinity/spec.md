## ADDED Requirements

### Requirement: One core implementation per rule, not copies

Behaviour added by sporvaerk MUST live in one shared helper per rule with its own tests: the photo-with-handles editor, the pocket-depth clamp and resolution, the drag-limit bisection, and the flat finger-hole outline.

#### Scenario: One photo handle editor serves every handle UI

- **WHEN** the paper corners, the point-to-point reference or the thickness handles are shown
- **THEN** each is a thin wrapper over `ImageHandleEditor`: only its default handles and its decoration differ

#### Scenario: The editor maths is tested without a DOM

- **WHEN** the fit, client-to-image mapping, zoom-at-cursor pan and zoom clamp helpers are run
- **THEN** they return the expected sizes, clamped points, unchanged pan at the centre and the zoom range limits

#### Scenario: One pocket depth clamp every caller uses

- **WHEN** a depth is clamped or a placement's inherited depth is resolved
- **THEN** `clampPocketDepth` / `resolvePocketDepth` give `min(maxDepth, max(5, …))` and the measured-thickness flag, and no inline clamp remains

#### Scenario: One bisection for tool and body drag limits

- **WHEN** a single outline is clamped against the padding limits
- **THEN** it is the one-polygon case of `clampBodyTranslation`, with the same stopping point

#### Scenario: The cutter and its chamfer share one finger-hole outline

- **WHEN** a stadium, rounded square, square, rectangle or filleted rectangle finger hole is cut and chamfered
- **THEN** both build their cross-section from `_hole_outline_cs`, and circle and cylinder return none

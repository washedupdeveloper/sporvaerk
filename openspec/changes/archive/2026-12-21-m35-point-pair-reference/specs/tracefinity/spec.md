## ADDED Requirements

### Requirement: A photo can be scaled by a point-to-point reference

The corners step MUST offer a Measure mode beside the paper corners: two draggable points on the upload and a typed real length in millimetres; mm per px is the length over the pixel distance, and everything traced afterwards is scaled by it. The pair MUST be at least 5 px apart.

#### Scenario: The reference scale is the length over the pixel distance

- **WHEN** two points 200 px apart are given as 100 mm
- **THEN** the scale is 0.5 mm per px

#### Scenario: Diagonal pairs measure the true distance

- **WHEN** points (0, 0) and (3, 4) are given as 10 mm
- **THEN** the pixel distance is 5 px and the scale is 2 mm per px

#### Scenario: A pair closer than 5 px is refused

- **WHEN** the points are 2 px apart
- **THEN** the page says the points are too close to scale and posts nothing; the server answers 400 for a pair under 5 px

#### Scenario: Measure mode posts the pair and the length

- **WHEN** Measure is chosen, the pair is placed and 50 mm is typed over 100 px
- **THEN** setReference is called with the two points and 50, the photo is scaled 0.5 mm per px and the tracer runs at that scale

### Requirement: The reference scale route scales a session without paper

POST /api/sessions/{id}/reference MUST set the session's scale_factor to the length over the pixel distance, reuse the upload as the corrected image (no warp), record scale_mode "reference" with the pair and clear corners and paper_size. Paper corners submitted afterwards MUST set scale_mode "paper" and clear the reference.

#### Scenario: The route returns the scale and the pixel distance

- **WHEN** the route gets a pair 1940 px apart as 194 mm
- **THEN** scale_factor is 0.1 mm per px, px_distance 1940, and the corrected image is the upload

#### Scenario: A reference-scaled trace lands at the real size

- **WHEN** the fixture photo is uploaded, scaled by its two top registration dots (194 mm) and traced
- **THEN** the traced tool measures 96 x 138 mm within tolerance

#### Scenario: Corners replace a reference

- **WHEN** corners are submitted for a session that had a reference
- **THEN** scale_mode is paper and scale_reference is cleared

#### Scenario: A session remembers which scale it used

- **WHEN** a session is dumped and reloaded with scale_mode reference and its pair
- **THEN** the mode and the pair round-trip

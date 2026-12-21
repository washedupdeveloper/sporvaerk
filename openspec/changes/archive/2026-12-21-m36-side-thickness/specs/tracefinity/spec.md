## ADDED Requirements

### Requirement: A tool's thickness is measured from a side profile photo

A tool MUST carry a thickness measured from a side photo: a `kind: side` session scaled by a point-to-point reference, traced for its silhouette, two thickness points seeded at its thickest column and draggable, saved by `POST /api/tools/{id}/thickness`. `thickness_mm` is the point span times the scale, rounded up to 0.1 mm, stored with the session, reference and points. Side sessions MUST NOT appear in the session list.

#### Scenario: The thickness rounds up to the next tenth

- **WHEN** the two thickness points are 74 px apart at 0.125 mm per px (9.25 mm)
- **THEN** the thickness is 9.3 mm

#### Scenario: The profile extremes span the thickest column

- **WHEN** a 60 mm side profile with a 5 mm shaft and a 9.5 mm head is traced at 10 px per mm
- **THEN** the two extremes are 95 px apart, the top at y 0 and the surface below at y 95, and the thickness is 9.5 mm

#### Scenario: A tilted silhouette still measures its thickness

- **WHEN** the same silhouette is rotated 18 degrees
- **THEN** the extremes are 95 px apart within 1.5 px

#### Scenario: Degenerate spans are refused

- **WHEN** the two points coincide or span more than 200 mm
- **THEN** the client shows no thickness, and the server answers 400

#### Scenario: The dialog walks photo, scale, thickness

- **WHEN** the side photo is uploaded, the prefilled length is used and Save is pressed
- **THEN** setReference, traceTools, getThicknessExtremes and setToolThickness are called in that order and the tool is updated with 9.5 mm

#### Scenario: The tool keeps the thickness and its side session

- **WHEN** the side profile task measured 9.5 mm from a session scaled by a 60 mm pair
- **THEN** the tool stores thickness_mm 9.5 with the session id, the 60 mm reference and the two points

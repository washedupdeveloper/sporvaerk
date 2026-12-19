## ADDED Requirements

### Requirement: The packaged Tracefinity offers a stadium finger slot

The patched Tracefinity MUST accept a finger hole with `shape: "stadium"`, where `width` is
the overall length in mm and `height` the diameter of the rounded ends in mm, keep those
fields on the tool, and cut a tube-shaped cavity with semicircular ends through the pocket
depth.

#### Scenario: The API stores a stadium finger slot

- **WHEN** a client updates a tool with `finger_holes: [{"shape": "stadium", "width": 40,
  "height": 20, ...}]`
- **THEN** reading the tool back returns one finger hole whose `shape` is `"stadium"` and
  whose `width` and `height` are 40 and 20

#### Scenario: The cutter is a capsule of the requested size

- **WHEN** the 3D cutter for a 40 x 20 mm stadium at rotation 0 and cutout depth 10 mm is built
- **THEN** its bounding box is 40 x 20 mm within 0.1 mm and its volume is the capsule area
  (W − H)·H + π(H/2)² times 10.01 mm within 2 %

#### Scenario: The cutter rotates

- **WHEN** the same stadium is built with rotation 90 degrees
- **THEN** its bounding box is 20 x 40 mm within 0.1 mm

#### Scenario: A chamfer is cut for a stadium

- **WHEN** the cutout chamfer is 1 mm
- **THEN** the chamfer solid spans 42 x 22 mm within 0.3 mm

#### Scenario: A bin with a stadium slot is watertight and lighter

- **WHEN** a 2 x 2 bin is generated with the slot straddling the pocket edge
- **THEN** the generated STL is watertight and its volume is smaller than the same bin
  without the slot

### Requirement: The tool editor offers the stadium slot

The patched frontend MUST include a stadium cutout mode (default 40 x 20 mm), draw it as a
capsule with rounded ends, and size it with the rectangle handles (corner resize, rotation).

#### Scenario: The built frontend contains the stadium slot

- **WHEN** `packages.tracefinity-frontend` is built
- **THEN** its output contains the text `Stadium slot`

#### Scenario: The patched frontend builds

- **WHEN** the frontend package is built from the patched source
- **THEN** the Next.js build succeeds

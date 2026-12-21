## REMOVED Requirements

### Requirement: The tool editor offers the stadium slot

**Reason**: The cutout palette is reduced to three shapes drawn by dragging: **Pill** (the stadium under its user-facing name), **Rounded square** and **Sphere**.
**Migration**: none. `stadium` and the other older shapes stay valid in the API and the generator, so saved tools keep cutting; they are only gone from the palette, and their labels read pill / sphere / rounded square.

## ADDED Requirements

### Requirement: The tool editor offers three cutouts, drawn by dragging

The patched frontend MUST offer three cutout modes: **Pill** (a stadium, default 40 x 20 mm), **Rounded square** (default 20 x 20 mm, corner radius a fifth of the short side) and **Sphere** (a ball dish, default radius 15 mm). A press starts a draw whose drag spans the whole shape (pill end to end, rounded square corner to corner, sphere edge to edge) with a live preview; the release commits it. A release under 2 mm is a click that places the default size at the press point.

#### Scenario: The palette lists three cutouts

- **WHEN** the tool editor's cutout menu is opened
- **THEN** it offers Pill, Rounded square and Sphere, and no Finger hole, Cylinder or Stadium slot entry

#### Scenario: The pill is drawn from one point to another

- **WHEN** the user presses at one point on the canvas in Pill mode and drags 30 mm to the right before releasing
- **THEN** one `stadium` cutout is saved, 30 mm long and 20 mm thick, centred on the drag midpoint, rotation 0

#### Scenario: The pill turns along a diagonal drag

- **WHEN** the drag runs down and to the right at 45 degrees
- **THEN** the saved pill's rotation is 45 degrees and its length is the drag distance

#### Scenario: A click places the default size

- **WHEN** the user presses and releases in Pill mode without dragging
- **THEN** one 40 x 20 mm pill is saved at the press point

#### Scenario: The click after the release does not place a second cutout

- **WHEN** the click event that follows the release reaches the canvas
- **THEN** no second cutout is added

#### Scenario: The rounded square and the sphere follow the drag

- **WHEN** the drag runs corner to corner in Rounded square mode, or edge to edge in Sphere mode
- **THEN** the saved cutout is a `rounded_square` with the dragged width and height, or a `circle` with the drag as its diameter

### Requirement: Every cutout reaches the cutout depth

Each cutout MUST cut to the resolved pocket depth (`depth_override`, then the polygon override, then the bin's `cutout_depth`). The rounded square MUST cut a flat-floored rounded-corner pocket at that depth. The sphere dish MUST be lowered until its bowl bottom sits on that floor (`depth - radius` below the surface), capped at the ball's diameter with a 0.5 mm rim, and its chamfer ring MUST be sized to the narrowed rim.

#### Scenario: The ball dish reaches the cutout depth

- **WHEN** a radius 15 mm sphere is cut in a 20 mm deep pocket
- **THEN** the cutter's floor is 20 mm below the top surface, not 15 mm

#### Scenario: The dish is capped at the ball's diameter

- **WHEN** a radius 5 mm sphere is cut in a 25 mm deep pocket
- **THEN** the floor is 9.5 mm below the surface (2r - 0.5 mm), while a cylinder of the same radius reaches 25 mm

#### Scenario: The chamfer ring sits on the dish rim

- **WHEN** the cutout chamfer is 1 mm on a radius 15 mm sphere in a 20 mm pocket
- **THEN** the chamfer cutter spans 2·sqrt(r² - (depth - r)²) + 2 mm, not the ball's 30 mm equator

#### Scenario: A rounded square cuts to the cutout depth

- **WHEN** a 20 x 20 mm rounded square is cut in a 10 mm deep pocket
- **THEN** the cutter is 20 x 20 mm, its floor is 10 mm below the surface, its volume is the rounded-rectangle area times 10 mm, and no vertex sits on the sharp bounding-box corner

### Requirement: A cutout rotation follows the editor canvas

A finger hole's `rotation` MUST be cut in the direction the editor draws it: the canvas rotates clockwise on a y-down frame, the generated STL mirrors y, so the cavity MUST be rotated by the negated angle and appear turned the same way as the canvas overlay.

#### Scenario: A rotated rectangle cuts along the editor rotation

- **WHEN** a 40 x 10 mm rectangle cutout with rotation 30 degrees is cut
- **THEN** its +x extreme sits at y = 5·cos 30 - 20·sin 30 = -5.67 mm in the generated mesh, below the axis as the canvas draws it

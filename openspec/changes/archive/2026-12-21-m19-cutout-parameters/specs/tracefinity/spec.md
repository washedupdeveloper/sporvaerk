## MODIFIED Requirements

### Requirement: The tool editor offers three cutouts, drawn by dragging

The patched frontend MUST offer three cutout modes: **Pill** (a stadium, default 40 x 24 mm), **Rounded square** (default 20 x 20 mm, corner radius a fifth of the short side) and **Sphere** (a ball dish, default radius 15 mm). A press starts a draw whose drag spans the whole shape; no draft is drawn on the press, only from the drag, and the release commits it. A release under 2 mm is a click placing the default at the press point.

#### Scenario: The palette lists three cutouts

- **WHEN** the tool editor's cutout menu is opened
- **THEN** it offers Pill, Rounded square and Sphere, and no Finger hole, Cylinder or Stadium slot entry

#### Scenario: The pill is drawn from one point to another

- **WHEN** the user presses at one point on the canvas in Pill mode and drags 30 mm to the right before releasing
- **THEN** one `stadium` cutout is saved, 30 mm long and 24 mm thick, centred on the drag midpoint, rotation 0

#### Scenario: No draft cutout appears before the drag moves

- **WHEN** the user presses the canvas in Pill mode and has not moved yet
- **THEN** no cutout is drawn; the draft appears only from the first drag past 2 mm and is the size the release will place

#### Scenario: The pill turns along a diagonal drag

- **WHEN** the drag runs down and to the right at 45 degrees
- **THEN** the saved pill's rotation is 45 degrees and its length is the drag distance

#### Scenario: A click places the default size

- **WHEN** the user presses and releases in Pill mode without dragging
- **THEN** one 40 x 24 mm pill is saved at the press point

#### Scenario: The click after the release does not place a second cutout

- **WHEN** the click event that follows the release reaches the canvas
- **THEN** no second cutout is added

#### Scenario: The rounded square and the sphere follow the drag

- **WHEN** the drag runs corner to corner in Rounded square mode, or edge to edge in Sphere mode
- **THEN** the saved cutout is a `rounded_square` with the dragged width and height, or a `circle` with the drag as its diameter

## ADDED Requirements

### Requirement: A selected cutout has typed parameters

The tool editor's cutout panel MUST show editable numeric parameters for the selected cutout and commit them on Enter: Length and Thickness for the pill, Width, Height and Corner radius for the rounded square (default 20 % of the short side, clamped to half of it), Radius for the sphere, Side for a square, and Rotation for the rectangular shapes. A Width or Height edit MUST also set the radius to half the long side, and the edit MUST mirror to the partner under symmetric editing.

#### Scenario: The pill's length and thickness are typed in

- **WHEN** a 40 x 24 mm pill is selected and its Length is typed as 55, then its Thickness as 30
- **THEN** the saved cutout is 55 mm long (radius 27.5) and then 30 mm thick

#### Scenario: A rotation is typed in

- **WHEN** the Rotation field is typed as 45
- **THEN** the saved cutout's rotation is 45 degrees

#### Scenario: A rounded square's corner radius is typed in

- **WHEN** a 20 x 20 rounded square is selected (its Corner field reads 4, the 20 % default) and typed as 7
- **THEN** the saved cutout carries `corner_radius` 7 and the cutter uses 7 mm corners

#### Scenario: The corner radius is clamped

- **WHEN** a rounded square's corner radius is 40 mm on a 20 x 20 mm cutout
- **THEN** the generator uses 10 mm corners; a 0 corner cuts a plain square

#### Scenario: A sphere's radius is typed in

- **WHEN** a radius 15 mm sphere is selected and its Radius is typed as 18
- **THEN** the saved cutout's radius is 18 mm and no Length field is shown

### Requirement: The cutout gizmo keeps a constant pixel size

The selection gizmo around a cutout MUST be sized in CSS pixels from the rendered canvas size, not from the viewBox: corner handles about 6 px in radius, the rotation handle about 10 px with a 16 px stem. The tool outline's own rotation zones MUST follow the same measure (6 px padding, 16 px corners).

#### Scenario: The handles stay small on a zoomed-out canvas

- **WHEN** the canvas is 1900 x 1000 CSS px showing a 1963 x 1599 viewBox
- **THEN** the gizmo scale is `max(zvbW / 1900, zvbH / 1000)` units per px, so a corner handle is 6 px in radius (about 10 units) instead of the old `10 x zvbW / 800` units (about 24 units, 15 px in radius)

#### Scenario: The handles grow with the window, not the viewBox

- **WHEN** the window or the zoom changes
- **THEN** `unitsPerPx` (max of viewBox width over pixel width and height over pixel height) rescales the gizmo so its on-screen size stays the same

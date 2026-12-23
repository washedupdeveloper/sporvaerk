# tracefinity Specification

## Purpose

Run Tracefinity (photos of tools to traced outlines and Gridfinity bins) from this flake on
127.0.0.1 in the WSL2 NixOS guest, with its state in one data directory and its model weights
pinned, so the tracing pipeline works offline and feeds the later storage artifacts.

## Requirements

### Requirement: The flake exposes Tracefinity as a package and a launcher app

The flake SHALL provide `packages.tracefinity` and `apps.tracefinity`, where the app starts
the Tracefinity web UI and API in the foreground against a state directory, and `--help`
prints usage and exits successfully without starting any process.

#### Scenario: Help is side-effect free

- **WHEN** a user runs `nix run .#tracefinity -- --help`
- **THEN** usage is printed, the exit status is 0, and no uvicorn, nginx or node process
  started by the launcher is running

#### Scenario: Fresh state dir serves the UI and API

- **WHEN** the launcher is started on a fresh state directory and an unused port
- **THEN** the API answers `GET /health` with `200` and the auth status reports
  `setup_required: true`, and the UI page returns an HTML document, all on `127.0.0.1`

### Requirement: All persistent state lives under one data directory

The launcher MUST confine every file Tracefinity writes to the data directory it is given:
processed-photo storage, rembg weights, the numba cache and `HOME`-relative files.

#### Scenario: State layout after a first boot

- **WHEN** the launcher runs against an empty directory
- **THEN** the files created are only `storage/`, `.u2net/`, `numba/` and `home/` at its top
  level, and `storage/` holds the Tracefinity JSON store and its per-account directories

### Requirement: The app boots and traces without network access

Once the model derivations are built, the launcher MUST start and the local tracer MUST run
with no network, using weights seeded from the pinned derivations.

#### Scenario: Offline boot with seeded weights

- **WHEN** the launcher runs with networking unavailable
- **THEN** the backend starts and `GET /health` answers `200`

#### Scenario: Seeded weights are the pinned files

- **WHEN** the launcher has seeded the model directory
- **THEN** `u2netp.onnx`, `isnet-general-use.onnx` and `birefnet-general-lite.onnx` are present
  under `$DATA/.u2net/models/` and each file's SHA-256 equals the hash pinned in the flake

### Requirement: A photo is traced into a saved tool and a printable bin

With a calibrated photo uploaded and corners set, the local `isnet` tracer SHOULD produce at
least one closed polygon, saving it MUST add a tool to the library, and generating a bin
from that tool MUST produce a non-empty, watertight STL.

#### Scenario: Trace, save and generate

- **WHEN** the fixture photo is uploaded, corners are set for A4, a trace is requested with
  the `isnet` tracer, the polygons are saved as tools and a bin is created and generated
- **THEN** the trace returns at least one polygon with three or more points, the saved tool
  appears in `GET /api/tools`, and the generated STL is non-empty and watertight

### Requirement: Stopping the launcher leaves no process behind

When the launcher exits, whether because it was signalled or because one of its processes
failed, it MUST terminate every process it started.

#### Scenario: No children survive the launcher

- **WHEN** the launcher is sent SIGTERM and then has exited
- **THEN** no uvicorn, nginx or Next `server.js` process from that run remains

### Requirement: Only packaged tracers are offered

The launcher MUST offer the tracers it packages with `birefnet-lite` first — the most capable
local model for CPU — and `isnet` second, so the default (primary) tracer, used when a trace
request names none and preselected by the UI, is `birefnet-lite`. A request naming a tracer
outside that set MUST be refused.

#### Scenario: The default tracer is BiRefNet Lite

- **WHEN** `GET /api/api-keys` is called on the running launcher
- **THEN** `provider_label` is `BiRefNet Lite` and `tracers[0].id` is `birefnet-lite`

#### Scenario: Unpackaged tracer is refused

- **WHEN** a trace is requested with `tracer: "inspyrenet"`
- **THEN** the API answers `400` and says the tracer is not available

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

### Requirement: The flake exposes a NixOS module that runs Tracefinity as a service

The flake SHALL expose `nixosModules.tracefinity`; with `services.sporvaerk.tracefinity.enable`
the NixOS unit `sporvaerk-tracefinity` MUST run the launcher with `--data-dir
/var/lib/tracefinity --port <port>` (default 3000), `StateDirectory=tracefinity`,
`After=network.target`, `DynamicUser=true`, an `ExecStartPost` that waits for `GET /health`
to answer 200 before the unit counts as started, and `AUTH_MODE` taken from `authMode`
(default `open`: no login; `native` restores it).

#### Scenario: The rendered unit carries the service contract

- **WHEN** a NixOS configuration enabling `services.sporvaerk.tracefinity` is evaluated
- **THEN** the `sporvaerk-tracefinity.service` text has `StateDirectory=tracefinity`, `After`
  including `network.target`, `DynamicUser=true`, `WantedBy=multi-user.target`, `ExecStart`
  running `tracefinity --data-dir /var/lib/tracefinity --port 3000`, and an `ExecStartPost`
  whose script polls `http://127.0.0.1:3000/health`

#### Scenario: The service is off unless enabled

- **WHEN** a NixOS configuration imports the module without setting `enable`
- **THEN** no `sporvaerk-tracefinity` service exists

#### Scenario: The port option reaches the launcher and the probe

- **WHEN** `services.sporvaerk.tracefinity.port = 3100`
- **THEN** `ExecStart` passes `--port 3100` and the `ExecStartPost` script polls
  `http://127.0.0.1:3100/health`

#### Scenario: Open auth is the default and native can be chosen

- **WHEN** a NixOS configuration enables `services.sporvaerk.tracefinity` without setting
  `authMode`
- **THEN** the rendered unit sets `AUTH_MODE=open`
- **AND** with `authMode = "native"` the unit sets `AUTH_MODE=native`

### Requirement: The local service runs without a login by default

`services.sporvaerk.tracefinity.authMode` MUST exist with type `open` | `native`, defaulting
to `open`. The rendered unit MUST carry `AUTH_MODE=<authMode>`, the launcher MUST use the
environment's `AUTH_MODE` when set (defaulting to `native` when run standalone), and with
`open` the UI and the API MUST serve the state with no account and no redirect to login.

#### Scenario: The rendered unit defaults to open auth

- **WHEN** a NixOS configuration enables `services.sporvaerk.tracefinity` without setting
  `authMode`
- **THEN** the unit text contains `AUTH_MODE=open`

#### Scenario: Native auth is still one option away

- **WHEN** `services.sporvaerk.tracefinity.authMode = "native"`
- **THEN** the unit text contains `AUTH_MODE=native`

#### Scenario: A fresh open-mode install needs no account

- **WHEN** the service runs with `AUTH_MODE=open` on a state directory with no `users.json`
- **THEN** `GET /api/auth/status` answers `mode: "open"`, `setup_required: false`, and
  `GET /api/tools` answers 200 without a cookie

### Requirement: Rotating a tool snaps to quarter turns and shows the angle

Rotating a placed tool in the bin editor MUST snap the angle to the nearest quarter turn
(0°, 90°, 180°, 270°) when the drag is within 7° of it, and MUST show the current angle in
degrees while the drag is in progress. Holding Shift MUST allow a free angle.

#### Scenario: The live angle is shown while rotating

- **WHEN** a tool in the bin editor is dragged by a corner rotate handle
- **THEN** the canvas shows the current rotation in whole degrees (e.g. `90°`) for the
  duration of the drag

#### Scenario: The angle locks onto 0/90/180/270

- **WHEN** the dragged rotation comes within 7° of a multiple of 90°
- **THEN** the rotation used is that multiple of 90°; outside the window the dragged angle is
  kept, and with Shift held no snapping is applied

### Requirement: The selected tool shows its rotation and steps in quarter turns

The bin editor toolbar MUST show the selected tool's rotation in whole degrees and MUST offer
±90° buttons that rotate its points, finger holes and interior rings about the vertex
centroid, with `rotation` normalised into [0, 360).

#### Scenario: The rotate buttons step in quarter turns

- **WHEN** the rotate-clockwise or rotate-counter-clockwise button is pressed for the
  selected tool
- **THEN** the tool turns by +90° or −90° and the toolbar readout shows the new angle

### Requirement: The tool editor polygon rotation snaps too

The tool editor's polygon rotate handle MUST snap the turn to the nearest quarter turn when
within 7° (Shift for free) and MUST show the turn in degrees while dragging.

#### Scenario: Polygon rotation readout

- **WHEN** the polygon rotate handle is dragged
- **THEN** a degree readout shows the snapped turn, and releasing commits the snapped angle

### Requirement: A bin can be nested with a parametric padding

Tracefinity MUST accept a bin-level `nest_padding` (mm, 0–20, default 0), include it in
auto-sized grids, and expose `POST /api/bins/{id}/nest`. Nesting MUST pack the cut pockets
in quarter turns into the smallest grid that keeps the padding as a rib: pockets at least
`nest_padding` apart and `nest_padding` from the inner wall, never doubled between tools.

#### Scenario: Nest packs the tools and shrinks the bin

- **WHEN** `POST /api/bins/{id}/nest` is called with `{"padding": 2}`
- **THEN** the placed tools have quarter-turn rotations, the pockets (outline grown by
  `cutout_clearance`) are at least 2 mm apart and at least `inset + 2` mm from the bin
  walls, `grid_x/grid_y` is the minimal grid for that group, and `nest_padding` is 2

#### Scenario: Padding is the rib between the cut pockets

- **WHEN** `POST /api/bins/{id}/nest` is called with `{"padding": 2}`
- **THEN** the cut pockets the generator would produce are at least 2 mm apart and at most
  3 mm apart (the rib is the padding, not twice it), and each pocket is at least
  `inset + 2` mm from the bin edge

#### Scenario: Nesting is deterministic and survives a reload

- **WHEN** the same bin is nested again with the same padding, and then read back
- **THEN** the placements are identical (drift below 1e-6 mm) on the repeat call and on
  `GET /api/bins/{id}`

#### Scenario: A bin with no tools is refused

- **WHEN** `POST /api/bins/{id}/nest` is called on a bin without placed tools
- **THEN** the API answers `400` with `bin has no tools placed`

### Requirement: The bin editor sidebar offers the padding and Nest tools

The bin editor sidebar MUST offer a **Padding** slider bound to `nest_padding` and a **Nest
tools** button that calls the nest endpoint. Auto-size MUST size the grid to the far extents
of the placed tools plus the wall margin `inset + clearance + padding`, and adding a tool
MUST keep `2 × (inset + clearance + padding) + 0.5` around it.

#### Scenario: Padding is a bin option in the sidebar

- **WHEN** the bin editor loads
- **THEN** the sidebar shows a Padding slider (0–10 mm, 0.5 mm steps), a Nest tools button
  sits under it, and auto-size takes the padding into account when it sizes the grid

### Requirement: The padding is enforced while editing

The bin editor MUST enforce the padding on hand placement, not only in Nest. It MUST draw
each tool's pocket band, keep-out halo and the boundary an outline may not cross, stop a
drag at the padding limit, warn about any gap that breaks the padding, and re-nest once
when a padding or clearance change breaks it.

#### Scenario: A drag stops at the padding

- **WHEN** a tool is dragged toward another tool or toward a bin wall
- **THEN** the drag stops when the pocket gap reaches `nest_padding` (or the pocket reaches
  `inset + nest_padding` from the wall) instead of overlapping

#### Scenario: A broken padding is flagged

- **WHEN** the layout has a pocket gap or wall margin below the padding (e.g. after raising
  the Padding or Clearance slider, or loading a bin saved that way)
- **THEN** the canvas shows a warning naming the gap and its required value, and a change of
  the Padding or Clearance slider re-packs the bin once

### Requirement: Auto-size resizes the grid and never moves the tools

With auto-size on, the bin editor MUST resize the grid around the placed tools and MUST NOT
move them: releasing a drag leaves the dragged tool at the dropped position and every other
tool where it was, whether or not the grid size changed.

#### Scenario: A tool released against the padding boundary stays there

- **WHEN** a tool is dragged until its outline touches the padding boundary and released,
  with auto-size on
- **THEN** the tool is saved at the dropped coordinates, the grid keeps its size, and the
  other placed tools keep their coordinates

#### Scenario: Moving one tool does not move the others

- **WHEN** one tool is dragged to a new position and released, with auto-size on
- **THEN** every other placed tool keeps its exact coordinates and the grid is the smallest
  one that holds the layout's far extents plus the wall margin

### Requirement: A bin can be optimised to the smallest container

Tracefinity MUST expose `POST /api/bins/{id}/optimise` (optional `padding`, `orientation` `wide`|`tall`) and a sidebar **Optimise layout** button with a Wide/Tall choice. It MUST pack the cut pockets in quarter turns into the smallest grid (fewest cells, then smaller perimeter) that keeps the padding rib, the wall margin, the clearance and the grid limits, as a container at least as wide as tall (`wide`) or at least as tall as wide (`tall`).

#### Scenario: Optimise shrinks the bin beyond the nest layout

- **WHEN** `POST /api/bins/{id}/optimise` is called with `{"padding": 0, "orientation": "wide"}` on three tools the greedy nest leaves in a 4x4 grid
- **THEN** the answer is a 5x3 grid (15 cells), the placements are at quarter turns, the pockets keep the padding between them and from the wall, and the grid is smaller than Nest's

#### Scenario: Wide and tall choose the shape without costing cells

- **WHEN** the same bin is optimised with `orientation` `wide` and then with `tall`
- **THEN** the wide grid has `grid_x >= grid_y`, the tall grid has `grid_y >= grid_x`, and both hold the tools in the same number of cells

#### Scenario: Optimise keeps the padding, clearance and grid limits in force

- **WHEN** `POST /api/bins/{id}/optimise` is called with `{"padding": 2}` at the bin's clearance of 1 mm
- **THEN** the pockets are at least 2 mm apart and at least `inset + 2` mm from the bin walls, `nest_padding` is 2, and a second identical call returns the same placements

#### Scenario: A bin with no tools is refused

- **WHEN** `POST /api/bins/{id}/optimise` is called on a bin without placed tools
- **THEN** the API answers `400` with `bin has no tools placed`

#### Scenario: The sidebar offers the optimise layout with a wide or tall choice

- **WHEN** the bin editor loads
- **THEN** the sidebar shows a Wide/Tall choice and an Optimise layout button under Nest tools, and pressing it calls the optimise endpoint with the chosen shape and the current padding

### Requirement: The web UI is branded sporvaerk

The packaged frontend MUST present the program as **sporvaerk** rather than Tracefinity: the HTML `<title>`, the header brand, the setup and login copy, and the unreachable-server notice MUST read sporvaerk. Internal names (storage keys, the bin drag MIME type, download file names and the upstream docs URL) stay unchanged.

#### Scenario: The served HTML is branded sporvaerk

- **WHEN** the launcher serves `/setup` before first-run setup
- **THEN** the HTML title reads `sporvaerk`, the header brand reads `sporvaerk`, the page says `Welcome to sporvaerk`, and the HTML contains no `Tracefinity`

#### Scenario: The login copy is branded sporvaerk

- **WHEN** `GET /login` is served
- **THEN** the page says `Sign in to your sporvaerk account.` and contains no `Tracefinity`

#### Scenario: The unreachable-server notice names sporvaerk

- **WHEN** the auth status request fails with HTTP 502
- **THEN** the notice reads `Can't reach the sporvaerk server (HTTP 502).` and offers the restart advice

#### Scenario: The brand rename is in the built bundle

- **WHEN** the built frontend is inspected
- **THEN** its bundle contains `Welcome to sporvaerk` and no `Tracefinity`

### Requirement: The app carries the sporvaerk logo

The packaged frontend MUST show the sporvaerk wrench logo as its header brand and browser icon: `icon-96.png` beside the header wordmark, `favicon.ico` plus a 32x32 PNG for the tab, and `apple-touch-icon.png` for touch devices. The upstream `favicon.svg` MUST be gone.

#### Scenario: The page links the sporvaerk logo

- **WHEN** the launcher serves `/setup`
- **THEN** the HTML has an `<img src="/icon-96.png">` header brand, a `favicon.ico` icon link, an `apple-touch-icon` link, and no `favicon.svg`

#### Scenario: The logo assets are served

- **WHEN** `/favicon.ico`, `/icon-96.png` and `/apple-touch-icon.png` are requested
- **THEN** each answers 200 with the ICO/PNG magic bytes, and `/favicon.svg` answers 404

#### Scenario: The old vector icon is retired

- **WHEN** the built frontend's static directory is inspected
- **THEN** `public/favicon.ico`, `public/favicon-32.png` and `public/apple-touch-icon.png` exist and `public/favicon.svg` does not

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

### Requirement: Cutout rotation snaps to quarter turns

Dragging a cutout's rotation handle or drawing a pill MUST snap the angle to the nearest quarter turn (0/90/180/270 degrees) when it is within the 7-degree window the bin editor uses, with Shift held to keep the raw angle. The typed Rotation field stays exact.

#### Scenario: Dragging the rotation handle near 90 degrees

- **WHEN** the rotation handle is dragged to 88 degrees from the hole's orientation
- **THEN** the cutout's rotation is 90 degrees; with Shift held the same drag gives 88

#### Scenario: Drawing a pill near an axis

- **WHEN** a pill is drawn at 1.7, 88.3, 178.3 or 271.7 degrees
- **THEN** its rotation is 0, 90, 180 or 270; at 11.3 degrees it stays 11.3

#### Scenario: Snapping can be switched off while drawing

- **WHEN** a pill is drawn at 1.7 degrees with `snapAngle: false` (Shift held)
- **THEN** its rotation is 1.72 degrees

#### Scenario: Typed rotation is not snapped

- **WHEN** the Rotation field is typed as 88
- **THEN** the cutout's rotation is 88 degrees

### Requirement: Clearance presets in the bin sidebar

The bin configurator MUST offer named clearance chips — Snug (0.5 mm), Standard (1.0 mm), Loose (2.0 mm) and Roomy (3.0 mm) — under the Clearance field, each with its millimetre value and a plain-language hint, the active chip marked `aria-pressed`, and a click writing that value into `cutout_clearance`; the numeric field stays editable and an unlisted value marks no chip.

#### Scenario: A chip writes its clearance

- **WHEN** the Loose chip is clicked
- **THEN** the config's `cutout_clearance` becomes 2.0 mm; Snug makes it 0.5 mm

#### Scenario: The matching chip is marked

- **WHEN** the clearance is 1.0, 3.0 or 1.3 mm
- **THEN** Standard, Roomy or no chip is `aria-pressed`, respectively

### Requirement: A finger-notch quick-add chip in the tool editor

The tool editor toolbar MUST offer a Finger notch button that adds a default stadium cutout — 40 x 24 mm, rotation 0 — centred on the tool outline's bounding box, selects it (the parameter panel opens on it) and switches to Select mode, in one history step; the Cutout menu's Pill entry names the 40 x 24 mm default.

#### Scenario: One click drops a notch in the middle of the tool

- **WHEN** Finger notch is clicked on a 20 x 20 mm outline
- **THEN** one stadium hole, 40 x 24 mm, is added at (10, 10) with rotation 0, and the panel shows Length 40

#### Scenario: The notch is ready to drag

- **WHEN** the notch has just been added
- **THEN** the editor is in Select mode with the notch selected, so a drag moves it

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

### Requirement: Undo and redo in the bin editor

The bin editor MUST keep a history of bin states (placed tools, text labels, bin config). Every committed change is one entry; a drag is one entry recorded when it ends; Nest, Optimise and Add tool each add one; loading the bin resets the history. Undo (the button or Ctrl+Z outside a text field) restores the previous state, Redo (button or Ctrl+Shift+Z) the next, both disabled at the ends of the stack, and a new change drops the redo branch.

#### Scenario: Undo walks back and redo walks forward

- **WHEN** two changes are committed and Undo is called twice, then Redo twice
- **THEN** the states come back in order and a further Undo or Redo returns nothing

#### Scenario: One drag is one undo step

- **WHEN** a drag commits several intermediate states between its start and its end
- **THEN** nothing is undoable until the drag ends, and one Undo then returns to the state before the drag

#### Scenario: A new change drops the redo branch

- **WHEN** an Undo is followed by a new commit
- **THEN** Redo is disabled

#### Scenario: Loading the bin resets the history

- **WHEN** the history is reset to the loaded bin
- **THEN** Undo and Redo are both unavailable

### Requirement: A length-unit preference for readouts

The bin page MUST offer an mm / in toggle beside the Dimensions heading, remembered in localStorage (`sporvaerk.units`, default mm) and shared by every readout: the Dimensions card (Width, Depth, Height, padding and wall) and the canvas footer bin size. Millimetres keep their text (`210 mm`, `210 x 168 mm`); inches use two decimals at 25.4 mm per inch (`8.27 x 6.61 in`). Editable fields stay in millimetres.

#### Scenario: A length formats in the chosen unit

- **WHEN** 42 mm, 42.5 mm and 25.4 mm are formatted in mm, and 42 mm in inches
- **THEN** they read `42 mm`, `42.5 mm`, `25.4 mm` and `1.65 in`

#### Scenario: A bin size formats in the chosen unit

- **WHEN** 210 x 168 mm is formatted in mm and in inches
- **THEN** it reads `210 x 168 mm` and `8.27 x 6.61 in`

#### Scenario: The toggle switches and remembers

- **WHEN** the `in` button is clicked
- **THEN** it is `aria-pressed`, `mm` is not, and `sporvaerk.units` holds `in`; a fresh toggle renders on `in`

#### Scenario: A missing preference means millimetres

- **WHEN** storage is empty
- **THEN** the unit is mm and `mm` is pressed

### Requirement: The Finger notch chip places a pinch notch on the long edge

The Finger notch button MUST add one 44 x 26 mm stadium cutout (thumb and index pads side by side) straddling the middle of the long edge: centre on the top edge, rotation 0, for a wide outline (width >= height); centre on the left edge, rotation 90, for a tall one — half inside, half opening the pocket wall, on the symmetry axis so it stays one centred notch, selected, in Select mode.

#### Scenario: A wide (or square) tool gets the notch on its top edge

- **WHEN** Finger notch is clicked on a 20 x 20 mm outline
- **THEN** one stadium cutout is added: 44 x 26 mm, rotation 0, at (10, 0), the parameter panel open on it

#### Scenario: A tall tool gets the notch on its left edge

- **WHEN** Finger notch is clicked on a 20 x 40 mm outline
- **THEN** one stadium cutout is added: 44 x 26 mm, rotation 90, at (0, 20)

#### Scenario: The notch is one, not a pair

- **WHEN** the chip places the notch at the edge midpoint
- **THEN** the notch centre lies on the symmetry axis and no mirror twin is added

### Requirement: A cutout is centred on the tool's centre line by default

A cutout MUST be placed as one cutout, its centre aligned to the tool's own centre line — the middle of its bounding box, perpendicular to the longer side — so it sits symmetric across the tool; Shift keeps the spot it was placed at. Dragging moves it alone and magnets the centre onto that line within 3 mm. Only while Mirror (symmetric editing) is on is a cutout mirrored, as a pair; outside Mirror mode Delete removes only the selected cutout.

#### Scenario: A cutout dropped off the centre line is moved onto it

- **WHEN** a pill is drawn with its centre 25.7 mm left of the centre line x = 10
- **THEN** one cutout is saved, at x = 10 (same y, length and thickness); no twin is created

#### Scenario: Shift keeps the spot it was placed at

- **WHEN** Shift is held during the drag
- **THEN** the cutout is saved at the spot it was drawn, still alone

#### Scenario: Dragging moves one cutout

- **WHEN** a notch at (-15, 10) is dragged to (-7, 14)
- **THEN** one cutout remains, at (-7, 14); no twin is created or moved

#### Scenario: The drag magnets onto the centre line

- **WHEN** a notch is dragged to x = 9.5, inside the 3 mm magnet of the line x = 10
- **THEN** its centre snaps onto x = 10

#### Scenario: Delete removes only the selected cutout

- **WHEN** Delete is pressed on one of two cutouts while Mirror is off
- **THEN** only that cutout is removed

#### Scenario: The centre line follows the tool's longer side

- **WHEN** the outline is 40 x 20 or 20 x 40 mm
- **THEN** the line is vertical at x = 20 or horizontal at y = 20, respectively

### Requirement: A cutout is its own body in the bin editor

In the bin editor every finger hole MUST be selectable and draggable on its own: pressing a cutout selects it, and dragging moves that cutout (its centre, snapped to the grid when Snap is on) without moving the tool outline or any other cutout. The selected cutout's depth override field and its Remove cutout button act on it alone, removing only that cutout from its tool.

#### Scenario: Dragging one cutout leaves the tool and the other cutouts alone

- **WHEN** the cutout h1 at (60, 40) is pressed and dragged to (70, 45) while a second cutout h2 sits at (90, 50)
- **THEN** h1 ends at (70, 45), h2 stays at (90, 50) and the tool's outline points are unchanged

#### Scenario: Removing a cutout leaves the tool

- **WHEN** a cutout is selected and Remove cutout is clicked
- **THEN** only that cutout is dropped from the tool's finger holes and the tool stays

### Requirement: A cutout stays selected after the press that selected it

A press on a cutout in the bin editor MUST leave it selected after the pointer is released: the `click` the browser dispatches on the canvas after a gesture MUST NOT clear the selection the press just made. A click on the empty canvas MUST still clear the selection.

#### Scenario: A press on a cutout keeps it selected after release

- **WHEN** a cutout is pressed and the pointer is released without moving — the browser then fires `click` on the canvas
- **THEN** the cutout is still selected: its resize grips and its rotate handle are shown

#### Scenario: A dragged cutout stays selected after release

- **WHEN** a cutout is pressed, dragged 10 mm and released, and the browser fires `click` on the canvas
- **THEN** the cutout is still selected and its handles remain

#### Scenario: A click on the empty canvas still deselects

- **WHEN** a cutout is selected and the background is pressed and released without touching a cutout
- **THEN** the selection is cleared and the handles are gone

### Requirement: A cutout respects the wall keep-out and the padding

A cutout dragged in the bin editor MUST stop at the same limits as a tool outline: its footprint keeps the wall margin (interior inset + clearance + padding) on every side and the outline gap (2 x clearance + padding) to every other tool, never to its own tool's outline. A tool drag, moving outline and cutouts together, stops when the outline or any of its cutouts reaches a limit first. A cutout that already breaks a limit is left free to move out.

#### Scenario: The cutout stops at the wall keep-out

- **WHEN** the cutout (44 mm foot) is dragged 90 mm left of x = 30 in a 126 mm bin with a 6.6 mm wall margin
- **THEN** it stops at x = 28.6 (half the footprint plus the margin)

#### Scenario: The cutout keeps the padding gap to another tool

- **WHEN** it is dragged right toward a tool whose outline starts at x = 100, with a 5 mm outline gap
- **THEN** it stops at x = 73 (22 mm half-foot + 5 mm gap + 100)

#### Scenario: Its own tool is not a limit

- **WHEN** the cutout is dragged across its own tool's outline (30, 30 to 30, 40)
- **THEN** it lands at (30, 40)

#### Scenario: A tool drag stops when its cutout reaches the wall first

- **WHEN** that tool is dragged 200 mm left
- **THEN** the drag stops with the outline at x = 8.6 and the cutout at x = 28.6, not the outline at 6.6

### Requirement: A selected cutout can be resized and rotated in the bin editor

A selected cutout in the bin editor MUST show resize grips — four corners for the rectangular family, one edge grip for a circle or square — and a rotate handle (rectangular family and square). A corner drag resizes it with the opposite corner pinned; the rotate handle turns it with the 7 degree quarter-turn magnet (Shift frees the turn). The resize stops where the footprint meets the wall keep-out or another tool's padding, and a turn that would cross a limit is not applied.

#### Scenario: The rotate handle turns the cutout

- **WHEN** the rotate handle is dragged from above the centre to level with it
- **THEN** the cutout's rotation is 90 degrees and its centre is unchanged

#### Scenario: A corner grip resizes with the opposite corner pinned

- **WHEN** the bottom-right grip at (52, 53) is dragged to (62, 63)
- **THEN** the cutout is 54 x 36 at (35, 45) — the top-left corner (8, 27) stays put

#### Scenario: The resize stops at another tool's padding

- **WHEN** that grip is dragged 148 mm right towards a tool starting at x = 100
- **THEN** the right edge stops at 95 (100 - 5 gap): width 87, centre x 51.5

#### Scenario: A turn across the wall is not applied

- **WHEN** a 44 x 26 cutout at (30, 20) is turned to 90 degrees, which would span y = -2..42
- **THEN** its rotation stays 0

### Requirement: A finger channel is a bin-level slot across several tools

A bin MUST hold finger channels: pill slots stored on the bin in bin-space millimetres, cut into the STL at the bin's cutout depth (or the channel's depth override) and owned by no tool. In the bin editor the Channel button adds a 60 x 26 mm stadium at the bin centre; a channel is selected, dragged — held only by the wall margin, so it may cross the tool outlines it joins — resized and rotated like a cutout; Remove cutout drops only the channel.

#### Scenario: The Channel button adds a 60 x 26 mm slot at the bin centre

- **WHEN** Channel is clicked in a 126 x 84 mm bin
- **THEN** one channel is added at (63, 42), 60 x 26 mm, rotation 0, shape stadium

#### Scenario: Dragging the channel stops at the wall margin

- **WHEN** the channel at (85, 40) is dragged 35 mm right
- **THEN** it stops at x = 89.4 (126 - 6.6 margin - 30 half-length); no tool moves

#### Scenario: A channel crosses the pockets it joins

- **WHEN** the channel at (85, 40) is dragged left to x = 5 across the tool outline at x 10..50
- **THEN** it lands at x = 36.6, inside that outline, held only by the 6.6 mm wall margin

#### Scenario: Remove cutout drops only the channel

- **WHEN** a channel is selected and Remove cutout is clicked
- **THEN** the channel list is empty and the placed tools are untouched

#### Scenario: The channel is cut at the cutout depth in bin space

- **WHEN** a stadium channel is generated with cutout depth 12 mm, offset (-63, -42), channel at (42, 21)
- **THEN** the cutter holds a 60 x 26 mm stadium centred at (-21, 21) with z from 18 to 30.01 mm

#### Scenario: The channel and the pocket share the same top and floor

- **WHEN** a 12 mm pocket and a 12 mm channel at wall top 30 mm overlap in plan
- **THEN** both cutters span z 18..30.01 and overlap, so the union cuts one slot across both

#### Scenario: A channel's depth override cuts shallower

- **WHEN** the channel carries depth_override 6 mm
- **THEN** its cutter spans 6 mm from the wall top

#### Scenario: The bin schema and requests carry the channels

- **WHEN** a BinModel, BinUpdateRequest and GenerateRequest hold a channel
- **THEN** the channel round-trips through model_dump and each schema

### Requirement: A channel's top edge is chamfered like the pockets

With `cutout_chamfer` above 0 a finger channel MUST get the same top-edge chamfer as a finger hole: the chamfer ring follows the channel footprint and is clamped to the channel's own depth minus 1 mm.

#### Scenario: The channel gets a chamfer ring at the wall top

- **WHEN** cutout_chamfer is 2 mm and a 60 x 26 mm stadium channel is cut with depth 12 mm at wall top 30 mm
- **THEN** the chamfer cutter spans 64 x 30 mm at the wall top and z 28..30.01 mm

#### Scenario: A shallow channel clamps its chamfer

- **WHEN** the channel's depth override is 4 mm and cutout_chamfer is 5 mm
- **THEN** the override resolves to the 5 mm minimum pocket and the chamfer is 4 mm deep (depth - 1 mm), 68 mm wide at the wall top

#### Scenario: A generated bin removes the channel's chamfer ring

- **WHEN** the same 2 x 2 bin with one pocket and one channel is generated with and without cutout_chamfer 2 mm
- **THEN** the chamfered bin is smaller by the tool pocket's chamfer plus more than 50 mm3 for the channel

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

### Requirement: A pocket's default depth is the tool's measured thickness

A placed tool without its own depth override MUST be cut at its measured thickness (`thickness_mm`, synced onto the placement), else at the bin's cutout depth; the generator's 5 mm floor and max depth still apply. The bin editor MUST show that default — a Measured N mm chip and a matching placeholder — on the tool and on each of its cutouts.

#### Scenario: The generator cuts to the override, else the thickness, else the bin depth

- **WHEN** a placement without an override whose tool measured 9.5 mm sits in a bin with cutout depth 20 mm at wall top 28 mm
- **THEN** its pocket floor is at 18.5 mm, while a placement whose tool has no thickness gets the 20 mm depth (floor at 8 mm)

#### Scenario: Sync carries the tool's thickness to the placement

- **WHEN** sync runs on a placement whose library tool carries thickness 9.5 mm
- **THEN** the placement stores thickness_mm 9.5 and reports changed once, then not

#### Scenario: The editor shows the measured thickness as the default

- **WHEN** a tool with thickness 9.5 mm and no override is selected in a bin with cutout depth 20 mm
- **THEN** the chip reads "Measured 9.5 mm" and the placeholder is 9.50; with an override of its own the chip is gone and reset returns to 9.50

#### Scenario: The default clamps like the generator

- **WHEN** the thickness is 2 mm, or 99 mm against a maximum depth of 21 mm
- **THEN** the default is 5 mm, or 21 mm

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

### Requirement: Text labels rotate with the same ability as tools and cutouts

A text label on the bin view MUST rotate by the shared rule: a corner handle drag snaps within 7° of a quarter turn unless Shift is held, the angle wraps into [0, 360), a degree readout shows while dragging, and the toolbar offers a readout with ±90° steps.

#### Scenario: The label magnet locks on the quarter turn

- **WHEN** a selected label is rotated by a drag to 4° short of a quarter turn
- **THEN** its rotation becomes 270° and the readout badge shows 270° while the handle is held

#### Scenario: Shift frees the label rotation

- **WHEN** the same drag is made with Shift held
- **THEN** the label takes the raw angle (274°), wrapped into [0, 360)

#### Scenario: The toolbar steps and reads out a label rotation

- **WHEN** a label at 180° is selected and the clockwise step is pressed
- **THEN** the toolbar shows 180° and asks for 270°

### Requirement: A finger channel stays inside the bin

A bin-level finger channel MUST be held inside the bin wall like a tool cutout in every state -- including after Nest or Optimise shrinks the grid under it -- MUST count towards the auto-size grid, and MUST be clipped to the bin interior when cut, whether or not the bin holds tools.

#### Scenario: A channel that already sticks out is dragged back in

- **WHEN** a channel sits past the wall margin and is dragged further out
- **THEN** it stops at the wall margin (drag delta clamped), and dragging inward moves it freely

#### Scenario: A channel is held off the top wall

- **WHEN** a channel is dragged upward past the wall
- **THEN** its centre stops at wall margin + half height

#### Scenario: Auto-size holds the channels

- **WHEN** a channel reaches further than every tool
- **THEN** the layout extent is the channel's footprint far edge

#### Scenario: The channel cutter is clipped to the interior

- **WHEN** a channel spans past the wall of a 3x2 bin
- **THEN** its cutter stops at the interior half-width and the generated bin loses exactly the clipped area times the cut depth

#### Scenario: Nest and Optimise pull the channel inside the new grid

- **WHEN** a 60 x 26 mm channel sits at x = 180 in a 6 x 4 bin and `POST /api/bins/{id}/nest` or `/optimise` packs the tools into a 5 x 4 grid at 10 mm padding (clearance 1, inset 2.6)
- **THEN** the channel centre becomes x = 166.4 (210 - 13.6 - 30) and its footprint keeps the 13.6 mm wall keep-out on every side

#### Scenario: A channel that already fits the keep-out is left where it is

- **WHEN** the channel's footprint is already inside the wall keep-out of the new grid
- **THEN** its coordinates are unchanged by the layout

### Requirement: A text label drags freely across the bin

A text label on the bin editor MUST follow the pointer anywhere inside a drag, crossing tool outlines in either direction; the drag MUST NOT be refused because it changes the zone its anchor is in. Its height MUST be resolved when the bin is generated from where the anchor lands: the pocket floor inside a cutout, the bin surface otherwise.

#### Scenario: A label left over a tool outline after Optimise layout can be dragged out

- **WHEN** Optimise layout or Nest tools leaves a label anchor inside a tool outline and the label is dragged to a point outside every outline
- **THEN** the label takes the dropped coordinates

#### Scenario: A label drags from the bin surface into a cutout in one move

- **WHEN** a label outside every tool outline is dragged so its anchor ends inside a tool outline
- **THEN** the label takes that position as well

### Requirement: The measure pair snaps to the tool outline

In Measure mode a dragged reference handle MUST snap to the tool's outer edge within 14
screen pixels, and the tool's axis MUST be drawn over the photo as one straight dashed guide
from its back to its tip (the edge itself is a snap target, not a drawing). The tool's tip and
back MUST be snap targets of their own within 24 screen pixels and MUST win over the rim and over
the Shift constraint. Holding Shift MUST constrain the drag to 45 degree rays from the other
handle.

#### Scenario: A handle near the tool's edge snaps onto it

- **WHEN** a reference handle is dragged to a point 2 px from a tool rim point at (160, 100) in the photo
- **THEN** the handle lands on (160, 100) and the pair records that point

#### Scenario: A handle dropped away from the tool keeps its position

- **WHEN** a reference handle is dragged to a point 60 px from the rim and 80 px from both ends
- **THEN** the handle takes the pointer position unchanged

#### Scenario: The outline is visible and read from the photo

- **WHEN** the Measure editor opens on a photo with a tool on a plain backdrop
- **THEN** one straight dashed axis guide joins the tip marker and the back marker over the photo, no dotted rim is drawn, and the outline points lie on the tool's edge, not in the backdrop

#### Scenario: A photo with no tool has no outline and no snap

- **WHEN** the photo is a single flat colour, or its foreground covers more than 60 % of the frame
- **THEN** no outline is found or drawn and a drag keeps the pointer position

#### Scenario: The same snap applies in the thickness dialog

- **WHEN** the thickness dialog's reference or thickness handles are dragged within reach of the tool's rim
- **THEN** they snap to the rim there too, because both dialogs render the same reference editor

#### Scenario: A handle near the tool tip snaps onto it

- **WHEN** a reference handle is dragged to a point 5.7 px from the tip at (100, 180)
- **THEN** the handle lands on the tip, inside the 24 px tip reach, rather than on the nearest rim point

#### Scenario: Holding Shift constrains the drag to a 45 degree ray

- **WHEN** a reference handle is dragged to (100, 102) with Shift held while the other handle is at (130, 100)
- **THEN** the handle lands on the horizontal ray at (100, 100), the projection of the drag

### Requirement: The tool's tip and back follow its long axis

The tool's tip and back MUST be the two points where its long axis (the long side of the rim's
minimum-area bounding rectangle) meets the tool's centre line across that axis, so the two points
are one straight line and their span is the tool's full length. Each MUST be drawn as a crosshair
marker. Fewer than three rim points MUST yield no tip or back.

#### Scenario: The ends are flush with the axis extremes on the centre line

- **WHEN** the rim is a 100 x 40 px rectangle, or any rim thicker at one end than the other (a 60 px handle end, a 10 px jaw end)
- **THEN** the back is at x 0 and the tip at x 100, both at the same height on the axis centre line, so the line cannot tilt, and the span is 100 px

#### Scenario: A diagonal tool's edge detection follows the diagonal

- **WHEN** the rim is a 100 x 10 px bar rotated 30 degrees
- **THEN** the tip and back are the centres of its two end faces, not the bounding-box corners

#### Scenario: Too few rim points yields nothing

- **WHEN** the outline has fewer than three points
- **THEN** there is no tip or back and no marker is drawn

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

### Requirement: The bin editor lists each placed tool on a card

The bin editor sidebar MUST show one row per placed tool with a thumbnail of its placed
outline, its name and its pocket-depth field (Default chip and reset arrow, or the measured
thickness). Each row MUST offer Duplicate and Delete: Duplicate places a copy beside the
source at the padding gap with a fresh placement id, and Delete removes that tool alone.
Both MUST go through the same change path as a canvas edit, so undo, the save and the STL
regeneration follow.

#### Scenario: The row shows a thumbnail of the tool

- **WHEN** a placed tool is listed on the card
- **THEN** its row holds a thumbnail SVG drawn from its placed outline

#### Scenario: Duplicate places a copy beside the tool

- **WHEN** Duplicate is clicked for a 40 mm-wide tool in a 126 x 84 mm bin at padding 3,
  clearance 1 (a 5 mm outline gap), with room to its right
- **THEN** the copy's outline starts 5 mm right of the source's right edge and ends inside
  the wall keep-out, with a fresh placed id and the source's rotation and depth override

#### Scenario: Duplicate takes another direction when the right side is full

- **WHEN** Duplicate is clicked for a tool flush against the right wall
- **THEN** the copy lands in the first direction that holds it with the gap to the source and
  the wall keep-out, not past the wall

#### Scenario: Delete removes only that tool

- **WHEN** Delete is clicked for one of two placed tools
- **THEN** the bin holds the other tool and the deleted one is gone, and the delete is saved

#### Scenario: A measured tool reads Measured on the card

- **WHEN** the placed tool carries a measured thickness and no depth override
- **THEN** the row's depth field reads Measured <n> mm

### Requirement: Cutout parameters can be typed in the bin editor

A selected cutout or finger channel in the bin editor MUST open a parameter panel with the
typed dimensions its shape has — Length, Thickness, Corner, Side, Radius, Rotation. A typed
value MUST be floored at 1 mm, keep the cutout's centre, and stop where the wall keep-out or
another tool's padding is reached, as the resize grips do.

#### Scenario: The panel opens for a selected cutout only

- **WHEN** a cutout is pressed in the bin editor
- **THEN** the parameter panel shows its shape name and its fields; with nothing selected the
  panel is absent

#### Scenario: A typed length is applied to the selected cutout

- **WHEN** 52 is typed in the Length field of a 44 x 26 mm pill at (63, 42) in a 126 x 84 mm bin
- **THEN** the cutout is 52 x 26 mm, centred at (63, 42)

#### Scenario: A typed length stops at the wall keep-out

- **WHEN** 400 is typed in the Length field of a pill centred at x = 30 in a 126 mm bin with a
  6.6 mm wall margin
- **THEN** the width stops at 46.8 (30 - w/2 = 6.6) and the centre is unchanged

#### Scenario: A typed size is floored at the minimum

- **WHEN** 0.2 is typed in a Width or Height field
- **THEN** that dimension becomes 1 mm (a Radius floors at 0.5 mm)

#### Scenario: A typed rotation and corner are taken

- **WHEN** 45 is typed in Rotation and 6 in Corner of a rounded square
- **THEN** the cutout's rotation is 45 and its corner_radius is 6

### Requirement: The bin editor has keyboard shortcuts, shown on its buttons

The bin editor MUST bind V (select tool), T (text tool), C (channel), G (snap), Delete and
Backspace (delete the selected tool, cutout or label), R and Shift+R (rotate 90°
clockwise/counter-clockwise), Ctrl/Cmd+D (duplicate the selected tool), Escape (deselect)
and `?` (open the shortcut list). Each shortcut MUST run the same handler as its toolbar
button, MUST be ignored while focus is in a text field, and MUST be shown on that button
and listed in the `?` dialog.

#### Scenario: T picks the text tool and V goes back to Select

- **WHEN** T is pressed, then V
- **THEN** the Text button reads pressed after T and the Select button after V

#### Scenario: Backspace deletes the selected cutout alone

- **WHEN** a cutout is selected and Backspace is pressed
- **THEN** the tool keeps its outline and its other cutout, and the selected cutout is gone

#### Scenario: Delete removes the selected tool

- **WHEN** a placed tool is selected and Delete is pressed
- **THEN** the bin holds no placed tool

#### Scenario: Escape clears the selection without deleting

- **WHEN** a tool is selected and Escape is pressed
- **THEN** nothing changes in the bin and the tool is no longer selected

#### Scenario: R and Shift+R turn the selection ±90°

- **WHEN** R is pressed with a tool at 0° and Shift+R after
- **THEN** the tool's rotation is 90° then 270° (a quarter turn clockwise, then back)

#### Scenario: Ctrl+D duplicates the selected tool

- **WHEN** Ctrl+D is pressed with a placed tool selected
- **THEN** the page's duplicate handler is asked for that tool's id

#### Scenario: The shortcut list opens with ? and closes with Escape

- **WHEN** `?` is pressed, then Escape
- **THEN** a dialog listing "Keyboard shortcuts" appears (with "Delete selection" and
  "Backspace" rows) and is gone after Escape

#### Scenario: A key typed into a field is not a shortcut

- **WHEN** T or Backspace is pressed while focus is in an input
- **THEN** the active tool does not change and nothing is deleted

#### Scenario: Every shortcut is on its button

- **WHEN** the toolbar is rendered
- **THEN** the Select, Text, Channel and Snap buttons show their key chip and carry
  `aria-keyshortcuts`, and a "Keyboard shortcuts" button opens the list

### Requirement: The tool editor has keyboard shortcuts, shown on its buttons

The tool editor MUST bind one key per toolbar mode and action (see the scenarios below),
each running the same handler as its button, ignored while focus is in a text field, and
shown on that button and in the `?` list. A mode whose button is disabled MUST NOT be
entered by key.

#### Scenario: V, A and X switch between the point modes

- **WHEN** A is pressed, then X, then V
- **THEN** the Add point button reads pressed, then Remove, then Select

#### Scenario: P, Q and O pick a cutout; N drops a finger notch

- **WHEN** P, Q and O are pressed in turn, then N
- **THEN** the cutout button reads Pill, Rounded square, Sphere, and N adds one 44 × 26 mm
  stadium cutout and returns to Select

#### Scenario: R turns the outline and Shift+R turns it back

- **WHEN** R is pressed with a 20 × 10 outline then Shift+R
- **THEN** the corner (0, 0) lands at (15, -5) clockwise and at (5, 15) counter-clockwise

#### Scenario: Delete removes the selected cutout

- **WHEN** a cutout is selected and Delete is pressed
- **THEN** the cutouts are empty

#### Scenario: Escape clears the selection and returns to Select

- **WHEN** a cutout is selected in Add point mode and Escape is pressed
- **THEN** Select reads pressed, the Delete button is gone, and no cutout changed

#### Scenario: The tool editor's shortcut list opens with ? and closes with Escape

- **WHEN** `?` is pressed, then Escape
- **THEN** a dialog listing "Finger notch", "Pill cutout" and the Cutouts group appears and
  is gone after Escape

#### Scenario: A key typed into a field is not a shortcut

- **WHEN** A or Backspace is pressed with focus in an input
- **THEN** the mode does not change and no cutout is deleted

### Requirement: History keys answer Ctrl+Y and ignore text fields

Undo and redo in the tool editor and the polygon editor (`useHistory`) and in the bin editor
MUST answer Ctrl/Cmd+Z (undo), Ctrl/Cmd+Shift+Z and Ctrl/Cmd+Y (redo), and MUST do nothing
while focus is in an input, textarea, select or contenteditable.

#### Scenario: Ctrl+Y redoes after an undo

- **WHEN** a change is made, undone, and Ctrl+Y is pressed
- **THEN** the change is redone

#### Scenario: Ctrl+Z in a field does not undo

- **WHEN** Ctrl+Z is pressed with focus inside an input
- **THEN** nothing is undone

### Requirement: Floating panels on the tool editor page stack in columns

The tool editor page MUST place its floating cards in two flex columns — the breadcrumb and
Projects cards in the left column, the Side profile card in the right column — and the
selected cutout's parameter panel MUST render in the right column under the Side profile
card, so no panel covers another or the centred toolbar. A standalone tool editor with no
host keeps the panel anchored at the right edge. The toolbar MUST stay between the columns.

#### Scenario: The two columns hold their cards in flow

- **WHEN** the tool editor page is rendered
- **THEN** an `editor-left-column` flex column holds the breadcrumb and the Projects card,
  and an `editor-right-column` flex column holds the Side profile card and a panel slot

#### Scenario: The cutout panel stacks under Side profile

- **WHEN** a cutout is selected in the tool editor page
- **THEN** the parameter panel is a descendant of the right column and comes after the Side
  profile card in it

#### Scenario: The standalone editor still shows the cutout panel

- **WHEN** the tool editor is rendered without a panel host (as the component tests do)
- **THEN** the parameter panel is still rendered and its fields can be typed into

### Requirement: The arrow keys nudge the selected item

In the bin editor the arrow keys MUST move the selected item one millimetre (ten with
Shift) — the whole tool with its cutouts and interior rings, the selected cutout alone, or
the selected label — through the same wall keep-out and padding gap the drag meets. Each
nudge MUST go through the change handlers (one undo step), do nothing when nothing is
selected, and be listed in the `?` shortcut list.

#### Scenario: The selected tool nudges 1 mm with its cutout

- **WHEN** ArrowRight is pressed with a tool at x 10..50 and its cutout at (30, 30)
- **THEN** the outline is at x 11..51 and the cutout at (31, 30)

#### Scenario: Shift nudges 10 mm

- **WHEN** Shift+ArrowLeft is pressed with a centred 40 mm tool at x 40..80
- **THEN** the outline is at x 30..70

#### Scenario: A nudge into the wall stops at the keep-out

- **WHEN** Shift+ArrowRight is pressed with an outline at x 70..118 in a 126 mm bin (wall
  margin 6.6 mm)
- **THEN** the outline's right edge stops at 119.4 mm

#### Scenario: A nudge stops at the padding gap

- **WHEN** a body whose gap to the next tool is exactly the padding limit is nudged towards it
- **THEN** it does not move

#### Scenario: A tool that already breaks the padding still moves freely

- **WHEN** a body that violates the padding is nudged
- **THEN** the full step is applied

#### Scenario: A cutout that already sticks out is pulled back to the wall keep-out

- **WHEN** a cutout spanning past the wall is nudged further out
- **THEN** the applied offset puts its edge on the wall margin instead

#### Scenario: Nudging a cutout moves only the cutout

- **WHEN** ArrowDown is pressed with a cutout selected
- **THEN** only that cutout moves (y 30 → 31) and the tool outline is unchanged

#### Scenario: A label nudges freely

- **WHEN** ArrowRight is pressed with a label selected
- **THEN** the label moves to x + 1

#### Scenario: Nothing selected, nothing nudged

- **WHEN** an arrow key is pressed with nothing selected
- **THEN** the change handlers are not called

#### Scenario: The shortcut list names the arrow keys

- **WHEN** `?` opens the shortcut list
- **THEN** it lists "Nudge right" and "Nudge down" with their Shift steps

### Requirement: The tool editor's outline transforms have keys

The tool editor MUST bind Shift+H (flip horizontal), Shift+V (flip vertical) and Shift+A
(auto-orient) to the same handlers as their toolbar buttons, list them in the `?` dialog,
show the chord on the buttons, and do nothing (without swallowing the event) when the page
offers no auto-orient or one is already running.

#### Scenario: Shift+H and Shift+V flip the outline on each axis

- **WHEN** Shift+H then Shift+V are pressed with an asymmetric outline
- **THEN** the points are mirrored left-right (a corner at (4, 10) moves to (18, 10)) and
  then top-bottom (to (4, -3))

#### Scenario: Shift+A asks the page to auto-orient and turns by the returned angle

- **WHEN** Shift+A is pressed with an `onAutoRotate` that resolves 30
- **THEN** it is called once and the outline is rotated by the returned angle

#### Scenario: Shift+A without a page handler changes nothing

- **WHEN** Shift+A is pressed with no `onAutoRotate` prop
- **THEN** the outline is unchanged

#### Scenario: The buttons carry their chords

- **WHEN** the toolbar is rendered
- **THEN** the Flip horizontally, Flip vertically and Auto-rotate buttons report
  `aria-keyshortcuts` Shift+H, Shift+V and Shift+A

### Requirement: The finger notch is discoverable and the printable size is one click

The tool editor's cutout dropdown MUST list a Finger notch entry with its key, and say
that a cutout can sit anywhere on the tool. The cutout parameter panel MUST offer a
printable-notch preset that sets a pill cutout to 40 × 24 mm (radius 20).

#### Scenario: The cutout menu lists the finger notch and the anywhere note

- **WHEN** the Cutout dropdown is opened
- **THEN** Pill, Rounded square, Sphere and Finger notch are buttons, a Finger notch button
  exists twice (toolbar and menu), and the note about sitting anywhere is shown

#### Scenario: The preset sets the selected pill to 40 × 24

- **WHEN** a 52 × 30 pill is selected and the Printable notch button is clicked
- **THEN** the cutout's width is 40, height 24 and radius 20

### Requirement: The bin page's sidebar collapses and the screen decides the layout

The bin editor page MUST show its settings sidebar 280 px wide by default and MUST collapse
it to a 36 px rail from a toggle (remembering the choice in `localStorage`). On a narrow
screen the canvas and the 3D preview MUST stack vertically; page height MUST use `dvh`.

#### Scenario: Collapsing to a rail hides the settings and is remembered

- **WHEN** the Collapse sidebar button is clicked
- **THEN** the sidebar reads `data-state=collapsed`, carries `w-9`, the Dimensions card is
  gone, the button is now Expand sidebar, and `sporvaerk:bin-sidebar` is `collapsed`

#### Scenario: A collapsed sidebar stays collapsed on the next visit

- **WHEN** the page is rendered with `sporvaerk:bin-sidebar` set to `collapsed`
- **THEN** the sidebar starts collapsed and the Expand sidebar button is offered

#### Scenario: Canvas and preview stack on a narrow screen

- **WHEN** the page is rendered
- **THEN** the canvas's container is a `flex-col` that becomes `lg:flex-row`

### Requirement: The flow strip names the next action

The flow strip MUST spell out the single next action beside the step list: "Add a tool from
the library" when nothing is placed, "Arrange the layout — the 3D preview follows" while the
preview is pending, "Saving the layout…" while the export is not ready, and "Export the bin"
once it is.

#### Scenario: The next action is shown for each state

- **WHEN** the strip renders with nothing placed, tools placed but no STL, or a ready STL
- **THEN** the `flow-next` element reads "Next: Add a tool from the library", "Next: Arrange
  the layout — the 3D preview follows", or "Next: Export the bin"

### Requirement: Every option with a caveat carries a ? that explains it

An option whose meaning is not evident MUST offer a "?" (`aria-label="About <option>"`)
whose tooltip explains it on hover and on keyboard focus. BinConfigurator's controls, the
bin's Dimensions rows (Width, Depth, Height, Padding), the 3D preview header and the flow
strip MUST carry one; the configurator's toggles MUST be switches (`role="switch"`,
`aria-checked`).

#### Scenario: The "?" is a named trigger with a tooltip

- **WHEN** a HelpTip with label "Clearance" renders
- **THEN** a button named "About Clearance" exists and the tooltip element carries the
  explanation, hidden by opacity until hover or focus

#### Scenario: The bin page's figures and preview can be explained

- **WHEN** the bin page is rendered
- **THEN** "About Width", "About Depth", "About Height", "About Padding", "About the 3D
  preview" and "About Clearance" exist, and the Height explainer mentions the 7 mm unit

#### Scenario: The flow strip explains itself

- **WHEN** the flow strip renders
- **THEN** an "About the flow" button exists and the step list still has four steps

### Requirement: Panel and sidebar widths follow the window

The tool editor's two panel columns and the bin's settings sidebar MUST take their width
from the CSS variables `--tool-left-col`, `--tool-right-col` and `--bin-sidebar-w`
(`clamp()` values), and the editor's toolbar band MUST stay between the columns by reading
the same two variables. Full-bleed pages MUST size themselves with `100dvh`.

#### Scenario: The columns and the band share the variables

- **WHEN** the tool page and the editor render
- **THEN** the left column is `w-[var(--tool-left-col)]`, the right
  `w-[var(--tool-right-col)]`, and the toolbar band is
  `left-[calc(var(--tool-left-col,280px)+50px)]`,
  `right-[calc(var(--tool-right-col,240px)+28px)]`

#### Scenario: The bin sidebar takes its width from the variable

- **WHEN** the bin sidebar is expanded
- **THEN** its width class is `w-[var(--bin-sidebar-w)]`

#### Scenario: The pages fill the dynamic viewport

- **WHEN** the tool page and the trace page render
- **THEN** their root uses `h-[calc(100dvh-44px)]`

### Requirement: Cutout defaults are named recommended sizes with the hand they fit

Each cutout default MUST be shown as a recommended size: the cutout menu lists the size
with a recommended note, and the selected cutout's panel offers **Use recommended · <size>**
with a "Fits …" line and a `?` carrying the basis. The basis MUST name the median adult hand
(50th-percentile widths: index 15.2, middle 15.4, thumb 16.4 mm) and note that a gloved
95th-percentile finger still clears; a cutout with no hand rule says so. Any size stays
editable.
#### Scenario: The table's sizes are the ones a click places

- **WHEN** the recommended table is read
- **THEN** its sizes equal the `lib/cutouts` constants (40 × 24, 44 × 26, 60 × 26, 30, 20 × 20)
  and each entry names its hand and its basis

#### Scenario: The cutout menu calls the sizes recommended

- **WHEN** the Cutout dropdown is opened
- **THEN** the note says the sizes are the recommended defaults for a bare hand or a work
  glove, and the Pill item's title names the hand it fits

#### Scenario: The panel resets a cutout to its recommended size

- **WHEN** a 52 × 30 pill is selected and **Use recommended · 40 × 24 mm** is clicked
- **THEN** the pill is 40 × 24 with radius 20, and the panel reads "Fits a bare hand or a
  work glove" with an "About the recommended size" `?`

#### Scenario: A sphere offers the recommended 30 mm dish

- **WHEN** a 4 mm-radius sphere cutout is selected
- **THEN** the panel offers **Use recommended · 30 mm** and clicking it sets the radius to 15

#### Scenario: The pill's basis is the median adult hand

- **WHEN** the pill's basis is read
- **THEN** it names the median adult hand (index 15.2 mm, middle 15.4 mm), the 50th
  percentile, the ~4 mm glove allowance and that a 95th-percentile finger still clears

#### Scenario: The pinch notch's basis is the median thumb and index

- **WHEN** the pinch notch's basis is read — the coach's `?` tooltip shows it
- **THEN** it names the median adult thumb (16.4 mm) and index finger (15.2 mm) and the
  44 mm span with clearance

#### Scenario: The sphere's basis names the median finger

- **WHEN** the sphere's basis is read
- **THEN** it names the median adult finger (~15 mm) against the ~28–30 mm opening, and the
  rounded square still reports no hand rule

### Requirement: A first-run coach offers the finger notch on a tool with no cutout

On a tool editor with no cutout, a coach MUST name the recommended finger notch (44 × 26 mm,
fits a bare hand or a work glove) with the basis behind a `?`, offer **Add the recommended
notch** (which drops it) and **Not now**, and MUST remember the choice so it does not return.

#### Scenario: The coach shows on an empty tool and adds the notch

- **WHEN** the tool editor renders with no finger holes and **Add the recommended notch** is
  clicked
- **THEN** a 44 × 26 stadium cutout is added and the coach is gone

#### Scenario: The coach stays away once there is a cutout or after a dismissal

- **WHEN** the tool already has a cutout, or the dismissal key is stored
- **THEN** no coach is rendered

### Requirement: An uploaded photo keeps its pixels on the way in

The upload MUST send the chosen file untouched, the server MUST store it byte-for-byte when it
needs no normalisation, the stored long edge MUST be at least 4096 px, a re-encode MUST use
JPEG quality 95 with full chroma, and the corrected photo MUST be stored lossless.
#### Scenario: An upright photo within the cap is stored byte-for-byte

- **WHEN** a 4032 × 3024 JPEG with no EXIF rotation is ingested with the stored cap
- **THEN** the stored bytes equal the upload, the ratio is 1.0 and the image stays 4032 × 3024

#### Scenario: The browser sends the File object, not a re-encode

- **WHEN** `uploadImage` is called with a File
- **THEN** the form's `image` field is that very File

#### Scenario: A re-encode keeps full chroma at the top quality

- **WHEN** an image is encoded as JPEG for storage
- **THEN** the decoded JPEG has 4:4:4 sampling and the quantisation tables of a quality-95,
  subsampling-0 save

#### Scenario: An EXIF-rotated upload is re-encoded at that quality

- **WHEN** a 64 × 48 JPEG tagged orientation 6 is ingested
- **THEN** the stored image is 48 × 64 with 4:4:4 sampling

#### Scenario: The corrected photo is lossless even from a JPEG upload

- **WHEN** corners are confirmed on a JPEG upload
- **THEN** the corrected file is a PNG (`_corrected.png`)

### Requirement: A session offers another photo in place of the one chosen

The trace page MUST offer **Choose another photo** at every step; choosing a file MUST upload
it and open the new session carrying the station and the loop; a session with outlines MUST ask
before replacing.
#### Scenario: Another photo opens a fresh session

- **WHEN** **Choose another photo** is clicked on the corners step and `bench.jpg` is picked
- **THEN** `uploadImage` is called with that File and the router opens `/trace/session-2`

#### Scenario: The station and the save-and-new loop carry over

- **WHEN** the session holds station-1 and the address has `loop=1`
- **THEN** the upload names station-1 and the router opens `/trace/session-2?station=station-1&loop=1`

#### Scenario: Outlines on the session make it ask first

- **WHEN** the session already has traced outlines and **Choose another photo** is clicked
- **THEN** a modal titled "Choose another photo?" appears, nothing is uploaded, and **Keep
  this photo** leaves the page as it was

#### Scenario: Confirming replaces the photo

- **WHEN** **Replace photo** is confirmed and a file is picked
- **THEN** `uploadImage` is called with that File and the router opens the new session

### Requirement: The cutout depth sits with the cutout's typed parameters

In the bin editor a selected cutout's **Depth** field MUST be rendered in the cutout parameter
panel beside the other typed fields, not in the toolbar; it keeps the inherited value as its
placeholder, the **Default** chip, the reset control and the bin's maximum clamp.

#### Scenario: The depth is a field of the cutout panel

- **WHEN** a cutout is selected in the bin editor
- **THEN** the parameter panel shows **Depth** with the inherited default as placeholder, a
  **Default** chip and a `?` naming the default and the maximum

#### Scenario: A typed depth sets the cutout's override

- **WHEN** 17 is typed in the panel's Depth field and committed
- **THEN** the cutout's `depth_override` is 17 and its width and height are unchanged

#### Scenario: The depth clamps to the bin maximum

- **WHEN** 8 is typed with a maximum of 7.25
- **THEN** the override is 7.25

#### Scenario: A measured thickness is the inherited default

- **WHEN** the holder tool has a measured thickness of 9.5 mm
- **THEN** the panel shows **Measured 9.5 mm** and a placeholder of 9.50

#### Scenario: Reset returns the cutout to the inherited depth

- **WHEN** the cutout has an override of 15 and its reset control is clicked
- **THEN** `depth_override` becomes null

#### Scenario: The toolbar no longer holds the cutout's depth

- **WHEN** a cutout is selected
- **THEN** the toolbar shows its shape summary and **Remove cutout** but no depth spinbutton

### Requirement: A finger hole is part of its tool's keep-out in the layout

Nest and Optimise layout MUST keep every placed tool's finger-hole footprints inside the wall
keep-out (`inset + clearance + padding`) and at least `2 × clearance + padding` from another
tool's outline, and MUST size the grid to hold them; a hole reaching past its tool's outline is
packed with it, not left to protrude.

#### Scenario: A dish past the outline keeps the wall keep-out

- **WHEN** a 100 x 50 tool with a sphere dish r15 at the middle of its top edge is nested and
  optimised at padding 0
- **THEN** the dish's footprint is at least `inset + clearance + padding` from every bin edge
  and `layout_violations` reports nothing

#### Scenario: The grid grows to hold the dish

- **WHEN** the dish reaches 20 mm past the top edge of a 100 x 50 tool
- **THEN** the packed grid is three units tall for both nest and optimise

#### Scenario: The dish keeps the padding to another tool

- **WHEN** two identical 120 x 30 tools, each with a dish r10 on its right edge, are packed at
  2 mm padding and 1 mm clearance
- **THEN** each dish is at least `2 × clearance + padding` from the other tool's outline
  (and from the other dish)

### Requirement: Auto-size, add-tool and the padding banner see a tool's cutouts

With auto-size on, the bin page MUST size the grid to include each placed tool's finger-hole
footprints; adding a tool MUST size and centre it by its outline and its cutouts; the padding
banner MUST flag a cutout inside the wall padding or closer to another tool than the outline
gap; and a bin created from tools MUST be sized to include their cutouts.

#### Scenario: The layout extent reaches over the cutouts

- **WHEN** a tool spans x 10..80, y 10..40 and holds a circle cutout r12 at (70, 45)
- **THEN** `layoutExtentMm` reports maxX 82 and maxY 57

#### Scenario: A cutout breaks the wall margin

- **WHEN** a tool at the wall limit holds a dish r10 centred at (12, 40)
- **THEN** `paddingViolations` reports one wall violation

#### Scenario: A cutout breaks the gap to another tool

- **WHEN** a dish r5 on the first tool's right edge reaches within 2 mm of the second tool's
  outline at 5 mm padding
- **THEN** `paddingViolations` reports one tool-gap violation

### Requirement: The launcher binds an IPv4 host, loopback by default

The launcher MUST accept `--host ADDR` (an IPv4 literal, default `127.0.0.1`) and write
`listen ADDR:PORT` into nginx; uvicorn and the Next server MUST stay on loopback; a value that
is not an IPv4 literal MUST be refused with exit 2.

#### Scenario: The default config is loopback-only

- **WHEN** the launcher starts without `--host`
- **THEN** `nginx.conf` holds `listen 127.0.0.1:PORT;` and the serving line names `127.0.0.1`

#### Scenario: --host 0.0.0.0 faces the network

- **WHEN** the launcher starts with `--host 0.0.0.0`
- **THEN** `nginx.conf` has `listen 0.0.0.0:PORT;`, the serving line names `0.0.0.0`, and
  `/health` still answers on `127.0.0.1`

#### Scenario: Garbage is refused

- **WHEN** `--host` is `localhost`, `127.0.0`, `127.0.0.256`, `0.0.0.0;id` or `0.0.0.0:80`
- **THEN** the launcher exits 2 and says the value must be an IPv4 address

### Requirement: Serving beyond loopback needs a login and a closed setup

The NixOS module MUST refuse (eval-time assertion) `host != 127.0.0.1` while `authMode` is
`open`, and while `authSetupEnabled` is true; `ExecStart` MUST pass `--host`, and
`AUTH_SETUP_ENABLED` MUST be set from `authSetupEnabled`. The default (`127.0.0.1`, open auth)
MUST not be refused.

#### Scenario: 0.0.0.0 under open auth is refused

- **WHEN** `services.sporvaerk.tracefinity = { enable = true; host = "0.0.0.0"; }`
- **THEN** the module's assertions fail and name `AUTH_MODE`

#### Scenario: 0.0.0.0 with setup still open is refused

- **WHEN** `host = "0.0.0.0"`, `authMode = "native"`, `authSetupEnabled` left true
- **THEN** one assertion fails and names `authSetupEnabled`

#### Scenario: 0.0.0.0 with auth native and setup closed is allowed

- **WHEN** `host = "0.0.0.0"`, `authMode = "native"`, `authSetupEnabled = false`
- **THEN** the unit has `--host 0.0.0.0`, `AUTH_MODE=native`, `AUTH_SETUP_ENABLED=false` and no
  assertion fails

### Requirement: A phone without a live camera takes the photo with its own camera app

Where the browser withholds `getUserMedia` (a phone on plain HTTP) and the pointer is coarse,
the uploader and the capture page MUST offer the phone's camera app through a file input with
`accept="image/*"` and `capture="environment"`, and the picked shot MUST upload by the same
path as a file. A live camera (secure context with `getUserMedia`) or a fine pointer MUST
leave the actions as they were.

#### Scenario: The uploader offers the camera app on a phone

- **WHEN** the pointer is coarse and `navigator.mediaDevices` is missing
- **THEN** the card shows **Take photo** and **Upload photo**; the first opens an input with
  `capture="environment"`, and its file goes to `onUpload`

#### Scenario: The capture page drops Start camera

- **WHEN** the capture page loads on a coarse pointer with no `getUserMedia`
- **THEN** `getUserMedia` is never called, **Start camera** is gone, **Take photo** uploads the
  file with the selected station, and the EXIF note says the camera distance check runs

#### Scenario: Desktop is unchanged

- **WHEN** `getUserMedia` exists in a secure context
- **THEN** no camera-app input is rendered and the capture page starts the camera as before

### Requirement: A photo whose paper was not found says the handles are a guess

When a session holds no detected corners and no station (corner_source none), the corners step
in the paper scale mode MUST NOT present the assumed inset quad as a detection: it shows a
warning that we could not find the paper, that the four handles are a guess to drag onto
paper's corners, or retake with a small gap of table around the sheet. Detected or
station corners MUST stay silent; a successful Redetect MUST drop the notice; the measure
mode MUST NOT show it.

#### Scenario: The phone photo that lost its sheet

- **WHEN** a session loads with `corners: null`, `detected_corners: null` and no station
- **THEN** the corners step shows "We couldn't find the paper in this photo" and says the four
  handles are a guess — drag them onto the paper's corners or retake with a gap around the sheet

#### Scenario: A detected or station-supplied quad stays quiet

- **WHEN** the session holds detected corners, or holds a station's corners with no detection
- **THEN** the notice is absent

#### Scenario: Redetect and the measure mode

- **WHEN** Redetect Corners succeeds, or the scale mode is Measure
- **THEN** the notice is gone

### Requirement: The phone camera-app path asks for a gap around the sheet

Where the phone's own camera app is offered (no live camera, coarse pointer), the capture page
and the uploader MUST show the hint to leave a small gap of table around the sheet before the
photo is taken; a live camera MUST NOT show it.

#### Scenario: The phone capture page

- **WHEN** the capture page loads on a coarse pointer with no `getUserMedia`
- **THEN** it shows "Leave a small gap of table around the sheet — a sheet that touches the edge
  of the picture can't be found"

#### Scenario: A desktop with the live camera

- **WHEN** `getUserMedia` runs
- **THEN** no gap hint is rendered

### Requirement: A tool's thickness is a profile along an axis, not one number

A tool MUST be able to carry a thickness profile measured from a side photo: stations along a
stored axis (`axis_deg`, degrees CCW from +x in the tool frame), a depth step, and the merged
depth bands. The axis defaults to the tool outline's long axis but MUST be settable to any
direction, the station count and the direction of the side photo (flip) MUST be settable, and
the profile MUST NOT claim a thickness above the tool's measured thickness.

#### Scenario: The Wera-shaped screwdriver

- **WHEN** a side photo of a 33 mm handle tapering to a 13 mm bit holder is measured with
  the default 16 stations along the long axis
- **THEN** the tool stores 16 stations, the thickest 33.0 mm, the thinnest 13.0 mm, and
  `axis_deg` equal to the outline's long axis

#### Scenario: The axis is a parameter, not an assumption

- **WHEN** the profile is measured with `axis_deg` set to the outline's long axis plus 90, or
  with flip on
- **THEN** the stations span the tool's extent along that axis, and flip reverses the order
  of the stations without moving their positions

#### Scenario: A tilted side photo

- **WHEN** the side silhouette is photographed at an angle
- **THEN** its own long axis is found and the station thicknesses are the same as square-on

### Requirement: The pocket floor follows the thickness profile

A tool with a profile MUST have its pocket cut in bands: the outline between two positions
along the profile axis, extruded to that band's depth. The depth at a station MUST be
`(t_max + t(u)) / 2` rounded up to the step; equal adjacent bands MUST merge; no band MUST be
deeper than `t_max`. An explicit depth override MUST cap every band. A tool with no profile,
or one whose stations all ask for the flat depth, MUST cut one flat pocket as before.

#### Scenario: Handle thick, chuck thin

- **WHEN** a 120 mm tool whose profile is 30 mm over its handle half and 12 mm over its bit
  holder half is cut
- **THEN** the handle band is 30 mm deep, the bit-holder band is 21 mm deep and 9 mm above the
  handle floor, and the two bands share an edge

#### Scenario: An override caps the bands

- **WHEN** the same tool is placed with a depth override of 16 mm
- **THEN** the whole pocket is 16 mm deep and flat; nothing is cut below 16 mm

#### Scenario: No profile means the old pocket

- **WHEN** a tool with only a measured thickness (no profile) is cut
- **THEN** the pocket is one flat extrusion at the resolved depth, byte-for-byte the geometry
  of the previous milestone

### Requirement: The depth step is the knob for foam and printing

The profile MUST carry a depth step (`step_mm`, 0.1 mm by default) and every band depth MUST
be rounded up to a multiple of it, so a coarse step collapses the profile into the few levels
a foam knife can cut and a fine step follows a printer's layers.

#### Scenario: A 0.1 mm step versus a 2 mm step

- **WHEN** the 33/13 mm profile is quantised at 0.1 mm and at 2 mm
- **THEN** the depths are 33.0 and 23.0 mm at 0.1 mm, and 34.0 and 24.0 mm at 2 mm

### Requirement: The profile travels with the tool and its placement

The profile MUST be synced from the library tool to every placement, the band edges MUST be
placed by fraction of the outline's own extent along the axis (not by its vertices), and the
axis MUST turn with the placement's rotation, so smoothing, clearance, the bin offset and a
rotation cannot move a level.

#### Scenario: A rotated placement

- **WHEN** a tool with a profile is placed and rotated 90 degrees
- **THEN** the generator's axis is the stored axis plus 90 degrees and the bands still cut the
  same two levels at the same fractions of the tool

#### Scenario: A denser outline

- **WHEN** the same profile is cut on the outline and on a smoothed, clearance-buffered,
  denser outline
- **THEN** the level edge sits at the same position along the tool on both

## MODIFIED Requirements

### Requirement: The home page's colours come from one token set

The UI's stylesheet MUST define its palette, type scale and radii as custom properties (a warm
graphite base, a raised panel, a glass edge, one orange accent) and the components MUST read
those variables rather than literal colours.

#### Scenario: The bundle carries the token block

- **WHEN** `nix build .#checks.x86_64-linux.ui-build` runs
- **THEN** the built CSS contains `--accent: #ff8a3d` and the bundle contains the Home copy

### Requirement: A tool card can be moved to the trash and the trash restored

Pressing a card's trash button MUST `POST /api/tools/{id}/trash`, remove the card from the
library and offer Undo. The library's `Trash` tab MUST list the trashed tools with `Restore`
and `Delete forever` per tool; `Delete forever` MUST ask before it purges, and `Empty trash`
MUST ask once inline.

#### Scenario: Trashing a card can be undone

- **WHEN** the user presses the trash button on a tool card and then Undo
- **THEN** the tool is back in the library with its card

#### Scenario: The trash tab restores a tool

- **WHEN** the user opens the Trash tab and presses Restore on a tool
- **THEN** the trash is empty and the tool is back in the library

#### Scenario: Empty trash confirms before it purges

- **WHEN** the user presses Empty trash and then Delete forever
- **THEN** the trashed tool is gone from the API and its stored bin is pruned with it

#### Scenario: Delete forever removes one tool

- **WHEN** the user presses Delete forever on one trashed tool and accepts the question
- **THEN** that tool is purged and the others stay in the trash

### Requirement: Generate bin stores the ring and opens its bin in one click

While an outline is traced and picked, the inspector MUST offer one primary control, **Generate
bin →**, which flushes any pending edit, stores the traced ring under the typed name (the next
free `tool N` when empty) with the typed thickness (none when empty), builds its bin with the
backend defaults, opens the bin view with only the new tool ticked and active, and stores that
bin (`POST /api/bins`) without further input. With no outline picked the control MUST NOT be
offered.

#### Scenario: The picked outline goes on to the bin in one click

- **WHEN** a trace has answered and the user presses Generate bin
- **THEN** the tool is stored as `tool N`, its bin is built with the backend defaults, the bin
  view opens with only `tool N` ticked and active, and the bin is stored without further input

#### Scenario: A name and thickness are kept

- **WHEN** the user types `spanner` and `12` and presses Generate bin
- **THEN** the stored tool is named `spanner` and is 12 mm thick

#### Scenario: Nothing picked offers no hand-off

- **WHEN** no outline is picked yet
- **THEN** the Generate bin control is not in the document

#### Scenario: A pending edit is stored before the bin is built

- **WHEN** a point was dragged less than 400 ms before the user presses Generate bin
- **THEN** the edited ring is posted before the tool is created, and the tool's outline is the
  edited ring point for point
#### Scenario: Leftover Home state does not leak into trace handoff

- **WHEN** a previous Home new-bin or saved-bin start existed before the user finishes a trace
  with Generate bin
- **THEN** the opened and saved bin contains only the newly traced tool


### Requirement: The bin view's parameters live in a collapsible drawer

The bin view MUST show a **Bin settings** drawer left of the 2D layout and 3D view, collapsible to a narrow rail with one toggle. It MUST hold Tools and collapsible Dimensions, Cutout, Base, Board and Tool groups. Closed groups MUST show their resolved value without controls. Outline points and thickness stations MUST have no raw textareas. Stations and depth step MUST be rows under Advanced.

#### Scenario: One toggle collapses the drawer and frees the panes

- **WHEN** the user presses the drawer toggle
- **THEN** the drawer shrinks to a rail with no parameter inputs in it, and the 2D layout and
  3D view take the width the drawer leaves; pressing it again restores the drawer

#### Scenario: A group hides its controls while its summary stays

- **WHEN** the user closes the Cutout group
- **THEN** its fields leave the document, and its summary still reads the depth, clearance
  and chamfer it holds

#### Scenario: The open groups are the parameters that are always relevant

- **WHEN** a tool's bin view opens
- **THEN** Dimensions, Cutout, Base, Board and Tool are open, so the bin and active tool finger-hole rows with their remove buttons are in view

#### Scenario: The drawer carries the tool's other parameters

- **WHEN** the user opens the Tool group
- **THEN** it carries the finger-hole list, the Outline turn and straighten controls and a
  thickness summary line (`2 stations · 13–33 mm · step 0.1 mm`, or that none is set) with an
  Edit stations section under it, no stations textarea and no outline points editor

#### Scenario: A tool is picked from the drawer's list

- **WHEN** the user presses another tool's row in the Tools group
- **THEN** that tool is loaded into the current bin if not yet placed, its row is marked
  active for the per-tool settings and meta line, and the current board is not replaced

### Requirement: Padding is a millimetre slider in the Cutout group

The Cutout group MUST offer a Padding slider beside its typed field (0–10 mm, step 0.5,
`data-testid` `padding-slider`) bound to `padding` on `/api/bins/layout`,
`/api/tools/{id}/bin` and the stored bin. Moving the slider or editing the field MUST rebuild
and store the bin once it settles. The Cutout summary MUST read `padding N mm` when N is
above zero and keep its three-part form at zero.

#### Scenario: The padding slider reaches the request

- **WHEN** the user drags the Padding slider to 2
- **THEN** the Padding field reads 2, the Cutout summary reads `20 mm deep · clearance 1 mm · no chamfer · padding 2 mm`, and the settled rebuild posts and stores `"padding":2`

#### Scenario: Padding 0 leaves the summary as it was

- **WHEN** the user sets the Padding slider to 0
- **THEN** the Cutout summary reads `20 mm deep · clearance 1 mm · no chamfer` and the settled rebuild posts and stores `"padding":0`

## ADDED Requirements

### Requirement: Finger holes are moved on the plane

The plane MUST draw each placed tool's finger holes, turned and shifted with the tool and
clipped to the interior. Dragging one MUST post that tool's hole list and rebuild the bin, and
Undo MUST put it back.

#### Scenario: A drag and its undo

- **WHEN** the user drags a finger hole and presses Undo
- **THEN** the tool's hole is back where it was and the bin is rebuilt

### Requirement: Server settings are shown as the start command

The library MUST offer a closed Server settings section that builds the server's start command
from the port, database, models folder, screen files folder, model runtime library and default
model for API calls. It MUST
NOT claim to change a running server.

#### Scenario: A port changes the command

- **WHEN** the user types 9000 as the port
- **THEN** the command shows `--port 9000`

### Requirement: A thickness profile is edited as stations

The Tool group MUST edit a stored tool's thickness profile as rows of position (percent of the
outline's length) and thickness, with a direction (the longer side until one is stored) and a
depth step, save them through
`POST /api/tools/{id}/thickness-profile`, show the depths the API returned and rebuild the bin.

#### Scenario: Two stations are saved

- **WHEN** the user adds stations at 10 % and 90 % and presses Save profile
- **THEN** the tool stores two stations and the positions read back as 10 and 90

### Requirement: Foam and tray show what will be cut

The foam view MUST show the planned SVG sheet and the tray view the planned STL. Changing a
setting MUST drop the previous preview and downloads. The finer settings MUST sit under
Advanced, and the tray MUST take an optional size in cells.

#### Scenario: A changed setting drops old files

- **WHEN** the user plans a foam sheet and then changes the drawer width
- **THEN** no preview or download is offered until the sheet is generated again

### Requirement: The bin follows every setting

A change to any bin setting MUST rebuild the bin once it settles and store it, so that the
downloaded STL is the bin on screen. The bin drawer MUST NOT show a permanent **Generate bin**
button; when a generation fails on a non-empty board, the error state MUST offer a **Retry**
control.

#### Scenario: A setting rebuilds without a button

- **WHEN** the user changes the clearance to 2
- **THEN** the bin is rebuilt and stored with clearance 2, and no Generate bin button exists in
  the drawer

#### Scenario: A failed generation offers Retry

- **WHEN** a bin rebuild fails
- **THEN** the error alert shows a Retry button that re-posts the board, and the button leaves
  once a rebuild succeeds

### Requirement: The drawer takes the finer settings under Advanced

Outer margin and a grid size in cells, top chamfer and padding, and each finger hole's position,
angle and (rounded square) corner radius MUST sit under an Advanced section of their group. A
typed grid holds until Fit grid or a tool is added or removed. A bin name MUST be settable and
kept across saves.

#### Scenario: A typed grid is stored

- **WHEN** the user types 3 into the grid width
- **THEN** the bin is rebuilt 3 cells wide and stored so

### Requirement: Taking the last tool off the board can be undone

Removing or unticking the last tool MUST empty the board as one undoable entry: the stored bin
is deleted, channels are cleared, and Undo restores it.

#### Scenario: Undo after the last tool

- **WHEN** the user removes the only tool and presses Undo
- **THEN** the board and its name are back and stored again

### Requirement: Redrawing an edited outline asks first

With hand edits on the ring, a new scale, a new trace, a smoothing change or a symmetry change
MUST ask before it runs, and MUST leave the ring and the control as they were when declined.

#### Scenario: Declining keeps the edits

- **WHEN** the user drags a point, moves the smoothing slider and declines the question
- **THEN** no `/smooth` request is made and the slider shows the ring's level

### Requirement: The measured length starts empty

The caliper measure's length field MUST start empty, and Apply MUST stay disabled until it
holds a number above 0.

#### Scenario: No scale from a number nobody typed

- **WHEN** the caliper measure is shown for the first time
- **THEN** the length field is empty and Apply caliper scale is disabled

### Requirement: The library lists tools newest first and lists the stored bins

The Tools tab MUST sort newest first by default, with oldest first and name as choices. The
Saved bins tab MUST list each stored bin with its tools and size, open that bin, and delete it
after asking.

#### Scenario: A stored bin reopens

- **WHEN** the user presses a bin in the Saved bins tab
- **THEN** the bin view shows that bin's board and no second bin is stored

### Requirement: Selected tools start a bin, a tray or a foam sheet

Each tool card MUST carry a checkbox. With tools checked the library MUST offer a new bin, tray
or foam sheet of exactly those tools.

#### Scenario: Two tools make one bin

- **WHEN** the user checks two tools and presses New bin
- **THEN** the bin view holds both side by side and the bin is stored

### Requirement: The app offers a light theme

Every view's header MUST carry one theme toggle. The app MUST start dark, and MUST keep the
user's choice across reloads. In the dark theme no part of the page's own surfaces is white: the
foam sheet preview is drawn inverted, without changing the downloaded files.

#### Scenario: The choice survives a reload

- **WHEN** the user switches to the light theme and reloads the page
- **THEN** the light palette is applied

### Requirement: A phone gets the view stops as a bottom bar

At 800 px wide or less the header's view stops MUST sit in a bar fixed to the bottom of the
screen, and the page MUST NOT scroll sideways.

#### Scenario: The stops move down

- **WHEN** the bin view is open at 447 px wide
- **THEN** Home, Trace, Bin, Foam and Tray are in a bar at the bottom edge

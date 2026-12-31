## ADDED Requirements

### Requirement: Switching the active tool preserves the current bin

Switching the active tool in the bin drawer MUST update which tool's per-tool settings
(finger holes, outline turn and straighten, thickness profile and header meta line) are shown
and MUST NOT change which stored bin row (identified by id only) is being written, its name,
its placements, or any pending debounced save.

#### Scenario: Clicking another placed tool keeps the stored bin and pending save

- **WHEN** a bin holding two tools has a pending or completed save under bin id `B` and name
  `bench drawer`, and the user clicks the second tool's row in the Tools section
- **THEN** the second tool becomes active for the Tool group and meta line, the placements and
  name remain `bench drawer`, no `GET /api/bins` reload runs, and the save writes to bin `B`

#### Scenario: Unticking the active tool moves active to a remaining tool

- **WHEN** a bin holds two tools with the first tool active and the user unticks the first
  tool (or presses its remove handle on the plane)
- **THEN** the first tool leaves the board, the second tool becomes the active tool, and the
  bin auto-fits and updates the same stored bin row

### Requirement: New bins start from the Home library

The Home library MUST offer a visible **New bin** action whenever at least one stored tool has
an outline — in the Home bar and when tool cards are checked — and the bin view MUST NOT offer
a **New bin** control. Pressing **New bin** with tools checked MUST open, fit and save a fresh
bin holding them; with none checked it MUST open an empty fresh bin.

#### Scenario: Starting a new bin from Home without pre-checking cards

- **WHEN** at least one tool has an outline and the user presses **New bin** in the Home bar
  with no card checkboxes ticked
- **THEN** the bin view opens on an empty unsaved board with every outlined tool listed
  unticked in the Tools section, and no **New bin** button exists in the bin drawer

#### Scenario: Starting a new bin from Home with checked cards

- **WHEN** the user checks one or more outlined tools on Home and presses **New bin**
- **THEN** the bin view opens a fresh board (never reusing an older stored bin) with those
  tools ticked, auto-fitted and saved as a new stored bin

#### Scenario: Opening a saved bin from Home uses its id

- **WHEN** the user opens a saved bin from Home's Saved bins tab
- **THEN** the bin view loads that stored row by its id only, and reports an error if that id
  is missing rather than opening another bin

## MODIFIED Requirements

### Requirement: Generate bin stores the ring and opens its bin in one click

While an outline is traced and picked, the inspector MUST offer one primary control, **Generate
bin →**, which flushes any pending edit, stores the traced ring under the typed name (the next
free `tool N` when empty) with the typed thickness (none when empty), builds its bin with the
backend defaults, opens the bin view with only the new tool ticked and active, and saves that
bin (`POST /api/bins`) without further user input. Any leftover library selection from Home
MUST NOT leak into the traced tool's bin. With no outline picked the control MUST NOT be
offered.

#### Scenario: The picked outline goes on to the bin in one click

- **WHEN** a trace has answered and the user presses Generate bin
- **THEN** the tool is stored as `tool N`, its bin is built with the backend defaults, the bin
  view opens with only `tool N` ticked and active, and the bin is stored via `POST /api/bins`
  without further input

#### Scenario: Leftover Home state does not leak into trace handoff

- **WHEN** a previous Home new-bin or saved-bin start existed before the user finishes a trace
  with Generate bin
- **THEN** the opened and saved bin contains only the newly traced tool

#### Scenario: Nothing picked offers no hand-off

- **WHEN** no outline is picked yet
- **THEN** the Generate bin control is not in the document

#### Scenario: A pending edit is stored before the bin is built

- **WHEN** a point was dragged less than 400 ms before the user presses Generate bin
- **THEN** the edited ring is posted before the tool is created, and the tool's outline is the
  edited ring point for point

### Requirement: Several tools share the layout plane

The board MUST hold a list of placements, show how many tools are on it, and use the drawer's
single **Tools** section to add and remove tools: every stored tool with an outline (at least
three points) MUST appear once with a checkbox whose checked state reflects whether the tool
is in this bin, and no `+ <name>` chips MUST appear in the Board group. Ticking a checkbox
MUST add the tool and auto-fit the grid; unticking MUST remove the tool through the same path
as the plane's remove handle. Clicking a row MUST load the tool into this bin if not yet
placed and make it the active tool for per-tool settings, with active and ticked states
visually distinct. An empty board MUST show the placeholder again and MUST delete its stored
bin by id.

#### Scenario: A second tool joins the board

- **WHEN** the user ticks `tool 2` in the Tools section on a board holding `tool 1`
- **THEN** the plane draws two pockets, one layout request is made with no `grid_x` or
  `grid_y`, and the Board group shows no `+ <name>` buttons

#### Scenario: Clicking an unplaced row loads and activates it

- **WHEN** `tool 2` is unticked and the user clicks `tool 2`'s row in the Tools section
- **THEN** `tool 2` becomes ticked and active, is added to the current board with an auto-fit,
  and `tool 1` remains on the board

#### Scenario: A tool already on the board is not added twice

- **WHEN** both `tool 1` and `tool 2` are ticked with `tool 1` active and the user clicks
  `tool 2`'s row in the Tools section
- **THEN** `tool 2` stays placed once, becomes active (visually distinct from `tool 1`'s
  ticked-only row), and no layout or bin-list request is sent

#### Scenario: The last tool leaves the board

- **WHEN** the user unticks (or removes on the plane) the only placed tool
- **THEN** no layout request is sent, the stored bin is deleted by id, the mesh is cleared and
  the placeholder is shown

### Requirement: Selecting a tool opens its stored bin

Opening a tool card from the Home library MUST ask `GET /api/bins?tool_id={id}`. With a stored
row, the plane MUST adopt its grid, placements and options and rebuild the mesh with the grid
named. With none it MUST start a fresh board holding that tool alone. Nothing MUST be written
on open. Selecting a tool row inside an already-open bin view MUST NOT load that tool's stored
bin or replace the current board.

#### Scenario: A stored bin comes back on reload

- **WHEN** a tool card with a stored bin is opened from the Home library
- **THEN** the plane shows its placements and grid and the mesh is rebuilt from them, with no
  write request

#### Scenario: A tool with no stored bin starts fresh

- **WHEN** a tool card the store has no bin for is opened from the Home library
- **THEN** the board holds that tool alone at the centre and nothing is written

#### Scenario: Selecting another tool does not merge boards

- **WHEN** a bin is open and the user clicks another tool's row in the drawer's Tools section
- **THEN** the current board is not replaced by that tool's other stored bins (opening a
  different tool from Home replaces the board instead of merging)

### Requirement: The bin view's parameters live in a collapsible drawer

The bin view MUST render a **Bin settings** drawer on the left of the 2D layout and the 3D
view, collapsing to a narrow rail by one toggle, holding the shared **Tools** section and the
bin's parameters as collapsible groups (Dimensions, Cutout, Base, Board, Tool). Each group's
summary MUST state its resolved value while collapsed, and the drawer MUST NOT show a group's
controls while that group is closed. It MUST NOT carry a textarea of raw outline points or
thickness stations; stations and the depth step are edited as rows under Advanced.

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
- **THEN** Dimensions, Cutout, Base, Board and Tool are open, so the channel rows and the
  finger-hole rows with their remove buttons are in view

#### Scenario: The drawer carries the tool's other parameters

- **WHEN** the user opens the Tool group
- **THEN** it carries the active tool's finger-hole list, the Outline turn and straighten
  controls and a thickness summary line (`2 stations · 13–33 mm · step 0.1 mm`, or that none
  is set) with an Edit stations section under it, no stations textarea and no outline points
  editor

#### Scenario: A tool is picked from the drawer's list

- **WHEN** the user presses another tool's row in the Tools section
- **THEN** that tool is loaded into the current bin if not yet placed, its row is marked
  active (distinct from ticked rows) and the meta line names it, without replacing the board

### Requirement: A discarded board can be undone

Removing or unticking the last tool on the board MUST record the discard as one history entry,
delete the stored row by id, and clear the placements, bin-level channels and mesh; Undo MUST
restore the board it removed (writing the stored row again through the normal save path), and
Redo of the discard MUST empty it again.

#### Scenario: New bin is undone

- **WHEN** the only placed tool on a board is unticked (or removed on the plane) and the user
  presses Undo
- **THEN** the board returns with its placements, name, options and channels, the bin is
  rebuilt for it, and the board is stored again

#### Scenario: Redo discards again

- **WHEN** the user presses Redo after undoing the last-tool removal
- **THEN** the board is empty and the stored row is gone again

#### Scenario: A discard clears the channels

- **WHEN** a board with a channel has its last tool removed and a tool is ticked again
- **THEN** the new board carries no leftover channel

## REMOVED Requirements

### Requirement: New bin discards the board

**Reason**: Starting a new bin moves to the Home library so the bin drawer no longer carries
an in-bin **New bin** button that wipes the open board.

**Migration**: Start a new bin from Home (**New bin**), or untick / remove the placed tools to
empty the current board.

## ADDED Requirements

### Requirement: Finger holes are placed from the plane

The plane MUST offer one finger-hole shape picker, including Channel. Right-click MUST open it at the pointer and use that point for placement. A hole placed over a tool pocket MUST be saved in the tool's coordinate frame and move and turn with that tool. A hole placed on empty floor MUST be saved on the bin.

#### Scenario: Right-click places a hole over a pocket

- **WHEN** the user right-clicks a tool pocket and picks a shape
- **THEN** the hole appears at the picked position and is saved with the tool
- **AND** translating or turning the tool carries the hole with it

#### Scenario: Right-click places a hole on empty floor

- **WHEN** the user right-clicks empty floor and picks a shape
- **THEN** the hole is saved with the bin and stays in place when a tool moves

### Requirement: Finger-hole cuts respect the wall and lip

Tool-owned and bin-owned finger-hole cuts MUST be clipped at the wall/lip inset.

#### Scenario: A tool-owned hole extends into the wall

- **WHEN** a tool-owned hole's cutter crosses the wall/lip inset
- **THEN** the solid contains only the portion of that cut inside the inset

## MODIFIED Requirements

### Requirement: The bin view's parameters live in a collapsible drawer

The bin view MUST show a **Bin settings** drawer left of the 2D layout and 3D view, collapsible to a narrow rail with one toggle. It MUST contain **Tools** and collapsible Dimensions, Cutout, Base, Board, and Tool groups. Closed groups MUST show their resolved value without controls. The drawer MUST NOT contain textareas for outline points or thickness stations; stations and depth step MUST be rows under Advanced.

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
- **THEN** it carries the active tool's finger-hole list, the Outline turn and straighten
  controls and a thickness summary line (`2 stations · 13–33 mm · step 0.1 mm`, or that none
  is set) with an Edit stations section under it, no stations textarea and no outline points
  editor

#### Scenario: A tool is picked from the drawer's list

- **WHEN** the user presses another tool's row in the Tools section
- **THEN** that tool is loaded into the current bin if not yet placed, its row is marked
  active (distinct from ticked rows) and the meta line names it, without replacing the board

### Requirement: A tool's finger holes are edited in the Tool group

The Tool group MUST edit existing holes on the active tool, with shape, applicable dimensions, depth and placement fields, individual removal and Clear holes. An empty depth uses the pocket depth. Edits MUST post through `POST /api/tools/{id}/finger-holes` and rebuild the bin.

#### Scenario: A finger hole is added from the Tool group

- **WHEN** the user places a hole over the active tool's pocket on the plane
- **THEN** the hole is posted to the tool, appears in the Tool group and the bin rebuilds


#### Scenario: A hole is removed from the Tool group

- **WHEN** the user presses the remove button on a hole
- **THEN** the holes left are posted, and with none left the bin is regenerated without it

#### Scenario: A hole's shape changes from the Tool group

- **WHEN** the user picks another shape for a hole
- **THEN** the row's fields follow the shape (radius for circle, cylinder, square; width and
  height for stadium, rectangle, rounded square), the posted cut carries the new shape and the
  bin is regenerated

#### Scenario: A hole is cut to its own depth

- **WHEN** the user types a depth into a hole's depth field
- **THEN** the posted cut carries that `depth_override` and the regenerated bin is cut at
  that depth; an empty field posts no override

### Requirement: A channel's shape and size are edited in its row

The Board group MUST list existing bin-owned finger holes. Each row MUST offer shape, applicable radius or width and height, optional depth and removal. Clear holes MUST remove the bin-owned holes. An empty depth uses the bin's cutout depth. Edits MUST post through `POST /api/bins/layout` and rebuild the bin.

#### Scenario: A channel's shape changes in the Board group

- **WHEN** the user picks another shape for a channel
- **THEN** the row's fields follow the shape, the posted channel carries the new shape at the
  same centre and the bin is regenerated

#### Scenario: A channel's size is typed in the Board group

- **WHEN** the user changes a channel's width or height
- **THEN** the posted channel carries that side and the bin is regenerated

#### Scenario: A channel is cut to its own depth

- **WHEN** the user types a depth into a channel's depth field
- **THEN** the posted channel carries that `depth_override` and the regenerated bin is cut at
  that depth; an empty field posts no override

### Requirement: A channel is drawn on the plane and can be dragged

The plane MUST draw every finger hole's footprint with a centre grip and rotation and removal handles. Dragging or nudging MUST move the hole, snapping on drop and clamping bin-owned holes to the keep-out. Arrows MUST nudge 0.5 mm (2 mm with Shift). Each edit MUST save to the current owner and rebuild the bin.

#### Scenario: A channel appears on the plane

- **WHEN** a board has one channel
- **THEN** the plane draws its rectangle at its centre, with `data-testid="channel-0"` and a
  grip point, and the cursor over it is the grabbing hand

#### Scenario: Dragging a channel moves it and the bin follows

- **WHEN** the user drags the channel and releases
- **THEN** the posted channel carries the new centre, clamped into the keep-out, and the bin
  is rebuilt for it

#### Scenario: A channel cannot be dragged into the wall

- **WHEN** a channel is dragged past the interior keep-out edge
- **THEN** its centre stops at the keep-out value for its footprint

#### Scenario: Arrow keys nudge the focused channel

- **WHEN** a channel is focused and an arrow key is pressed
- **THEN** its centre moves 0.5 mm (2 mm with Shift), clamped, and the bin is rebuilt

#### Scenario: A channel is removed from the plane

- **WHEN** the user presses the red remove handle beside a channel
- **THEN** that channel is taken off the board and the bin is rebuilt without it

#### Scenario: A tool-owned finger hole is rotated and removed on the plane

- **WHEN** the user rotates a tool-owned hole using its turn handle and then removes it using its remove handle
- **THEN** the new angle and subsequent removal are saved to the tool, rebuilding the bin after each edit

### Requirement: A pill at the top of the 2D plane holds its tools

The 2D pane MUST show a centred toolbar with Select (V, pressed), Finger hole (C), Snap (G, Off, 1 mm and 5 mm), Recenter and Keyboard shortcuts (?). Finger hole MUST open a shape picker with the bin centre as its placement point. The pill MUST use generic parts that take no bin state. The Board group MUST omit snap and placement controls.

#### Scenario: The pill sits centred over the plane

- **WHEN** the bin view opens
- **THEN** a toolbar labelled `Layout plane` is centred at the top of the 2D pane, Select is pressed, and the drawer's Board group has no `snap-step` select and no finger-hole placement button

#### Scenario: Channel adds a scoop and is disabled without a grid

- **WHEN** the user presses Finger hole in the toolbar
- **THEN** the shape picker opens and choosing Channel places that shape at the bin centre
- **AND** the button is disabled without a grid


#### Scenario: Recenter fits the grid to the placed tools

- **WHEN** the user presses Recenter
- **THEN** the board is posted in the fit mode and the grid takes the tools' size

#### Scenario: The plane keys act

- **WHEN** focus is not in a field and the user presses C, G or ?
- **THEN** C opens the finger-hole shape picker, G toggles snap and ? opens the shortcut list


#### Scenario: The key list names every plane key

- **WHEN** the user presses ? or the keyboard button
- **THEN** the list shows Select (V), Finger hole (C), Snap (G) and Keyboard shortcuts (?)

### Requirement: The bin editor undoes and redoes board changes

The bin view MUST record committed changes to the grid, placements, tool and bin finger holes, and bin options. Outside text fields, Ctrl+Z MUST undo and Ctrl+Shift+Z or Ctrl+Y MUST redo. Undo and Redo buttons MUST be disabled at the ends of the stack. Undo and redo MUST restore the board and rebuild the bin.

#### Scenario: A placement change undoes and redoes

- **WHEN** a placed tool moves and the user presses Undo
- **THEN** the board returns to the previous placement and the bin is rebuilt for it

#### Scenario: A drag burst is one entry

- **WHEN** a tool is nudged several times in one burst
- **THEN** one Undo returns the board to where it was before the burst

#### Scenario: A new change drops the redo tail

- **WHEN** the user undoes and then makes a different change
- **THEN** Redo is disabled and the discarded entries are gone

#### Scenario: Loading a bin starts a fresh history

- **WHEN** another tool's stored bin is opened
- **THEN** Undo is disabled until a change is made

#### Scenario: Undo restores a tool-owned finger hole

- **WHEN** the user drags a tool-owned hole and presses Undo
- **THEN** the tool's saved hole returns to its previous position and the bin rebuilds

### Requirement: A stored tool's outline can be turned or straightened

The Tool group MUST offer Turn (-45 to 45°, step 0.1) and Straighten via the tool's turn and straighten API routes. The API MUST turn the outline and its holes about the centre and recenter on the bounding box. Straighten MUST report the angle to one decimal or that the long axis is already plumb. An outline rotation MUST rebuild the bin and start fresh undo history.

#### Scenario: A turn rotates the outline and rebuilds the bin

- **WHEN** the user sets Turn to 90 and presses Turn
- **THEN** the outline is turned 90° clockwise about its centre, the field returns to 0 and the bin rebuilds

#### Scenario: Straighten turns the long axis plumb

- **WHEN** the user presses Straighten on an outline whose long axis is 0.8° off
- **THEN** the API turns the outline by the plumb angle and the note reads `long axis straightened by 0.8°`

#### Scenario: An already-plumb outline is left alone

- **WHEN** the outline's long axis is already plumb
- **THEN** the API answers 0° and the note reads `long axis already plumb`

#### Scenario: Changing the outline rotation starts fresh history

- **WHEN** the user turns the stored outline or Straighten changes its angle
- **THEN** Undo and Redo are disabled until a new edit is made

## REMOVED Requirements

### Requirement: A bin's finger channels are edited in the Board group

**Reason**: The plane places finger holes and the drawer edits existing holes for each owner.
**Migration**: Use Finger hole on the plane and choose Channel for that shape.

### Requirement: The notch follows a dip in the outline

**Reason**: Finger-hole placement is explicit.
**Migration**: Pick the desired shape and position on the plane.

# The workflow today (branch `fixes-port`)

Notes to go with `workflow-settings.csv`. They come from reading the code, not from running the
app. The stage numbers match the CSV.

## The path

The main path is **Library → Scale → Trace → Outline → Bin → Download**. Foam cut sheet and
Gridfinity tray are two side paths that start from the library.

Scale, Trace and Outline share one screen. Bin layout, settings, pocket shaping and preview share
another.

## By stage

### 0. Navigation
- The library has its own header. Other screens add Back and the Home / Trace / Bin / Foam / Tray
  stops.

### 1. Library
- One photo makes one tool. Tools are named "tool N" until renamed.
- The "Recent" sort lists the oldest tool first.
- The file picker offers any image, but only JPG and PNG are read.
- Deleting one tool forever has no confirm step. Emptying the trash does.

### 2. Scale
- The app looks for a sheet of paper. With none found it starts on the caliper method.
- The measured length is pre-filled with 100.
- Apply scale also starts the trace.

### 3. Trace
- Two models can be picked. The more accurate one is the default.
- Tracing again drops point edits without asking.

### 4. Outline
- Smoothing and symmetry redraw the outline, which also drops point edits.
- Point edits save themselves, so Reset only drops the last unsaved ones.
- Traced inner holes are counted on screen but not saved with the tool.
- Generate bin saves the tool and builds the bin. No name or thickness is asked.

### 5. Bin layout
- The 2D plane holds several tools and the finger channels.
- Removing the last tool deletes the saved bin, and Undo cannot bring it back. New bin can be
  undone.

### 6. Bin settings
- Height, depth, chamfer, clearance, padding, lip and magnets wait for Generate bin (or another
  change that rebuilds). Outer margin rebuilds by itself.

### 7. Pocket shaping
- Finger holes belong to the tool. Channels belong to the bin.
- Finger holes are not drawn on the 2D plane and cannot be moved or turned on screen.
- Undo on the bin screen covers the board, not finger holes or outline turns.
- Thickness can only be set when a tool is created through the API, and thickness profiles only
  through the API. A tool traced on screen has neither.

### 8. Preview and export
- Download gives the last generated bin, even if settings changed since.

### 9 and 10. Foam and tray
- Both are forms with a text summary. Neither shows a picture of the layout.
- Fit clearance starts at 0.4 mm here and at 1 mm on the bin screen.
- The tray uses one pocket depth for every tool and ignores tool thickness.

### 11. Server setup
- Port, database, model folder and default model are set when the server starts. None has a screen
  control.

## Columns in the CSV

| Column | Meaning |
| --- | --- |
| `id` | one row per feature or setting |
| `stage_number`, `workflow_stage` | the stage |
| `substep_number`, `substep` | the step inside the stage |
| `feature` | what the user can do or see |
| `setting` | the name in the code, empty for plain actions |
| `control_type`, `default`, `range_or_options` | the control and its values |
| `access` | `screen` (screen only), `backend only` (no screen control) or `screen + backend` |
| `takes_effect` | when a changed setting applies |
| `relevance` | `core`, `supporting` or `advanced` |
| `category`, `tags` | for grouping screens later |
| `notes` | behaviour worth knowing for the redesign |

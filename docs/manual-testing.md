# Manual testing — the tool → bin loop

How to run sporvaerk against a throwaway database and drive the whole chain: a photo of a
tool on a sheet of paper, its traced outline, the bin auto-sized around it, the STL downloaded
and looked at in 3D.

Nothing here writes into the repo or your home directory: the database lives in a fresh
temporary directory, and the built UI is read out of the store.

## 1. Run it

Two processes in one terminal, or two terminals. The binary serves both the API and the UI.

```bash
# a throwaway database, a free port
db="$(mktemp -d)/sporvaerk.db"
nix run .#serve -- --port 8787 --db "$db"
# → sporvaerk: listening on 127.0.0.1:8787
#   sporvaerk: db /tmp/…/sporvaerk.db
#   sporvaerk: ui <store path>
```

`nix run .#serve` passes `--port`, `--db` and `--ui-dir` through: the last one points at the
built SPA. Open http://127.0.0.1:8787/ — the tool library and the bin panel are there.
Each tool card opens its bin when you click the thumbnail or the meta line. Two things on the
card differ: **click the name** and it becomes a focused text field holding the current name,
with the text selected — type, then **Enter** commits (blanks and unchanged names close by
themselves and post nothing), **Escape** cancels, and clicking away commits by the same rule;
**click the trash button** in the top-right corner (muted at rest, `--danger` on hover) to
move the tool to the trash without opening the bin — the card leaves the library, the bar
shows **Trash (n)**, and the tool's stored bins
keep their placements so a restore brings the layout back whole. **Trash (n)** opens the trash
panel: each card offers **Restore** and **Delete forever**, and **Empty trash** asks once inline
(**Delete forever** / **Cancel**) because it is permanent — purging a tool prunes its stored
bins. `← Library` returns to the grid.

For a develop loop the Vite preview proxies `/api` to 127.0.0.1:8787:

```bash
cd ui && pnpm dev        # http://127.0.0.1:5173, proxies /api and /health
```

## 2. Trace a photo

The trace view is one workbench: the photo or its traced result in the centre, and an
inspector on the right whose sections — **Scale**, **Trace**, **Outline** — collapse to the
value they resolved (the sheet and mm/px, the model and candidate count, the point count and
size). There is no step bar: every view but home carries one **← Back** control in the header,
labelled with where it goes (**← Back to home**, **← Back to the trace**, **← Back to the bin**),
which returns to the view you came from; beside it the **Home · Trace · Bin** stops jump straight
to a view, the current one marked. The brand still returns to the home library — and it no
longer throws the photo away: from home a **← Return to the trace in play** control appears
while a photo is still on the workbench.

1. **Photo** — drop a photo of the tool lying flat on a sheet (A4, Letter, A3 or Tabloid) with
   the whole sheet in frame, or on any flat surface if you have a caliper measurement. Or drag a
   file in, or click to choose one. `tests/fixtures/a4-tool.jpg` is a good one to try.
2. **Scale & trace** — the workbench opens on the **Scale** section: **scroll to zoom about the
   cursor** (50% up to 2000%, 1.15 per notch), **drag the photo to pan**, and the toolbar's `−` /
   percentage / `+` / **Fit** do the same from the buttons. Zoom in before placing a corner: at
   100% a corner is only good to a few photo pixels. A handle keeps the same size on screen at
   every zoom, and a focused handle moves one image pixel per arrow key (Shift = 10). Two scale
   paths, both core:
   - **Paper corners**: four handles land on the detected sheet corners (drag them onto the
     paper's own corners), pick the sheet size, press **Apply paper scale**.
   - **Caliper measure**: switch to it, drag the two handles onto the ends of the part you
     measured, type the length in millimetres, press **Apply caliper scale**. The panel shows the
     pixel span the handles cover, so the drag can be checked against the typed length.
   The mm/px the panel shows is the one the API answered. **Confirming the scale also traces**
   in the chosen model — **BiRefNet lite** (most accurate, ~7 s) or **ISNet** (fast, ~0.4 s) —
   so there is no separate trace click; **Trace again** re-runs it (e.g. after switching model).
3. The result view shows the rectified sheet with the **traced mask washed over the photo** in
   the accent colour and each candidate outline drawn on top. The **Scale** section's summary
   carries a quiet **Adjust the scale** control (it reads **← Back to the traced result** when
   pressed), which shows the corner handles again with their own zoom and pan intact; the
   canvas toolbar holds only the zoom controls after a trace. The
   **show the mask overlay** checkbox hides the wash to read the outline alone. With more
   than one candidate the **Outline** section lists them with a check mark on the picked
   row; with exactly one candidate no picker is shown. The point editor is on the moment the
   traced ring is on screen: no Edit click and no Save button. A dock floats centred over the
   canvas: one row of buttons, each **icon + label + key badge** (**Edit** `V` or `A`,
   **Remove point** `X`, **Undo**, **Redo**, **Reset**, **Keys** `?`), the active mode lit;
   `?` or **Keys** opens the full shortcut list. Edit is the default mode and does both jobs
   in one view: drag a point to move it, or press the outline to insert a point on the
   nearest edge (the new point is dragged by the same gesture). A press within the grab reach
   of an existing point always moves that point, never inserts a neighbour. In Edit mode every
   edge midpoint carries a smaller green suggestion dot: press one to insert a point there
   (the ring itself takes a press too); the dots vanish in Remove mode. The cursor says what
   a press will do: the grabbing hand over a point, the add cursor over a dot or the ring,
   the plain arrow elsewhere (empty canvas still pans), and the closed hand while
   dragging; Remove mode points at a vertex. **Remove point**
   stays a separate armed mode (red nodes) because deletion is destructive — `Esc` returns
   to Edit. A press away from the ring pans the view. Every committed edit is stored as it lands (about
   400 ms later, `POST /api/traces/{id}/outline`); the hint line reads **saving…**, **saved**
   or **not saved**. The inspector's one primary button is **Generate bin →**: it lands any
   pending edit, stores the traced ring as **tool N** (the first free number, or the typed
   name), builds and saves its single-tool bin with the defaults, and opens the bin view with
   only that new tool ticked and active.
4. **Bin & 3D** — the bin view opens on the new tool with its bin already built and saved. On
   the left a collapsible **Bin settings** drawer holds the shared **Tools** list (add, remove,
   or switch the active tool — see section 4; each row draws the tool's own outline) and the
   groups **Dimensions** (height units and outer margin as sliders beside their fields, grid
   readout; the outer margin is the dotted keep-out — default 5 mm, 1–20 mm in 0.5 mm steps,
   and the summary names it), **Cutout**
   (depth, top chamfer, clearance and tool margin as sliders beside their fields, each with a `?`
   tip on hover or focus), **Base** (stacking lip and magnets as switches),
   **Board** (placed count and save state, Fit grid, Undo/Redo, bin name, channel rows, Clear
   channels) and **Tool** (the active tool's finger
   holes, the outline's turn and straighten controls and thickness stations). Fields share a wrapping row that
   fills the drawer before it stacks;
   the depth slider stops at the ceiling the API reported. Labels read at 12 px or more and
   each parameter carries a `?` tip on hover or focus. The drawer and the two panes fit one
   screen: the 2D plane scales the bin to its pane instead of sizing the pane to the bin. A
   channel is drawn above the pockets, so a press on an overlap moves the channel; a moved tool
   or channel shows a reset handle that puts it back where it was before that move. The plane's
   own tools sit in a pill centred at the top of the 2D pane — Select (V), Channel (C), Snap (G),
   Recenter and the `?` key list — while the drawer's Board group keeps Fit grid, Undo/Redo,
   the bin name, the channel rows and Clear channels. Every channel also carries a red remove handle on
   the plane, below its reset handle, that takes it off the board — hovering a remove handle
   highlights the element it would remove, along with the handle itself; the Board group's channel
   rows and Clear channels, and the Tool group's finger-hole rows and Clear holes, are open
   with the bin view. The plane's strokes keep one screen width, whatever
   the pane size: the keep-out, floor and grid lines 1 px, and a placed tool's pocket and a
   channel a 1 px dotted line at 55% of their colour over a 16% fill, so the outline reads as a
   hairline rather than a border. The drawer's Tool group turns the stored outline (a Turn
   field in degrees plus a Turn button) and straightens it: Straighten turns the outline's
   long axis plumb and the note reads `long axis straightened by N deg` (or `long axis
   already plumb`), and the bin rebuilds. Clicking a pocket, a channel or a handle leaves no focus box
   (the browser draws its default ring in millimetres on an SVG control); keyboard focus shows
   through the element's own dotted outline instead. Board and Tool open with the bin view
   (channels and finger holes are edited there); Dimensions, Cutout and Base close to a summary
   of what they decided, so the drawer stays short; the drawer itself collapses to a rail with
   the ◀ toggle so the panes take the width. To the right: the tool meta line, the volume / triangle count / grid /
   watertightness, the STL link, and the 2D layout beside the 3D view. Every setting rebuilds the
   bin automatically once it settles (if a rebuild fails, the error shows a **Retry** button). The header's **← Back to the trace**
   returns to the workbench with the ring intact; a bin opened from the library with no photo in
   play offers **← Back to home** instead.
5. The 3D view: drag to orbit, wheel to zoom, **Home / Top / Front / Right / Fit** for the
   camera, **Edges** toggles solid ↔ translucent edges, and the axis gizmo at bottom-right shows
   which way is which. The bin rests on a 10 mm grid floor.
   When the bin changes — a tool added, removed, dragged or refitted — the solid and its
   edge lines redraw together; no outline from the previous bin stays on screen.

From the shell, the same flow is `POST /api/traces` (raw JPEG/PNG body) → `POST
/api/traces/{id}/sheet` (or `/reference`) → `POST /api/traces/{id}/trace` (`{"model": "birefnet-v2-lite"}`) →
`POST /api/traces/{id}/to-tool`. `GET /api/traces/{id}/corrected` is the corrected PNG and `GET
/api/traces/{id}/mask` the traced mask as an accent-tinted RGBA PNG the corrected photo's size.

## 3. Put real outlines in

Three traced outlines from the legacy install ship as fixtures. They are millimetres in the
tool's own frame (centred on the tool), with the legacy scale factor already applied:

| Fixture | Bounding box | Points |
| --- | --- | --- |
| `legacy-104x17` | 103.9 × 17.0 mm | 115 |
| `legacy-120x20` | 119.6 × 19.5 mm | 115 |
| `legacy-98x66` | 98.4 × 67.3 mm | 224 |

Seed a fresh database through the API (the same `POST /api/tools` the trace step makes):

```bash
nix run .#demo-seed -- http://127.0.0.1:8787
# seeded legacy-104x17 → 3 tools
```

## 4. Generate a bin

In the UI select the tool, then in the **Bin** panel:

- **Height units** (default 4 = 28 mm wall top)
- **Outer margin (mm)** (default 5; the wall/lip rule is the floor — nothing is cut closer to
  the bin edge than this)
- **Cutout depth (mm)** (default 20)
- **Top chamfer (mm)** (default 0 = no bevel; 0.5–2 mm is a real bevel)
- **stacking lip**, **magnets** checkboxes (both on by default)

The **Bin & 3D** view is split in two: the **2D layout plane** on the left and the **3D
view** on the right.

- The 2D plane draws the bin's grid at its pitch, the dashed interior **keep-out** the outer
  margin leaves (5 mm by default; the wall/lip rule is its floor) — drawn from the interior
  rectangle the API reports, so it is the rect the cut was clipped to — and one pocket per placed tool drawn as the ring the
  API cut for it (`/api/bins/layout?rings=1`) — grown by the fit clearance and clipped to the
  keep-out, so a 7 mm neck cut at clearance 5 is drawn 17 mm wide, as it is cut — with its
  **margin band** (the tool margin / 2 around it) drawn dashed under it; a dragged tool stops
  at another tool's band and the API pushes any overlapping placement apart so two tools
  share the band (a 5 mm tool margin is a 5 mm gap). A channel is
  drawn as its footprint ring (a rounded rectangle of its shape and size) at the centre the
  API clamped, clipped to the same rect. Dragging a tool: **Shift** locks the move to its
  dominant axis, **Ctrl** lines the tool up with the other tools' centres, edges and handles
  (finger holes), the channels and the bin interior, snapping within 3 mm and drawing a guide.
  Turning: **Shift** snaps to 15 degree steps, **Ctrl** to another tool's angle. Each channel
  row's **Pinned to** select pins it to a
  tool on the board: moving or turning that tool carries the channel (centre and rotation)
  with it, and the channel never moves the tool. Raising the **Outer margin** slider moves the keep-out at once and pulls every
  placed tool and channel inside it, then rebuilds the bin; the margin is stored with the bin. Each tool carries a centre grip, a
  round **turn** handle and a red **remove** handle on its own right edge. **Drag** an
  outline to move it; the placement is clamped inside the keep-out. **Drag** the turn handle
  to turn the tool to any angle: it snaps to 0/90/180/270 degrees within 2 degrees of one
  (Shift and Ctrl snap as above) and shows the angle in degrees while the drag runs; a click
  turns it 90 degrees. Press the red X to take it off the board. **Scroll** over the plane to
  zoom about the cursor (50% to 2000%, the trace step's range) and **drag the floor** to pan;
  the − / % / + / Fit bar in the plane's corner steps the zoom about the centre, and a new
  grid returns to fit. Handles keep their size on screen at any zoom.
- The drawer's **Tools** section lists every stored tool with an outline, each with a checkbox
  (ticked = placed in this bin, visually distinct from the active row). Ticking adds the tool
  and auto-fits; unticking removes it (moving active to another tool still in the bin when the
  active tool is removed); clicking a row loads the tool into this bin if needed and makes it
  active for the **Tool** group without replacing the board. The **Board** group reads **N
  tools on the board** and offers **Fit grid** and **Undo / Redo**. In the plane pill, **Snap**
  (Off / 1 mm / 5 mm) rounds a dropped tool's
  centre to that step before the keep-out clamp. With a placed tool focused (click it), the
  arrow keys nudge it 0.5 mm, 2 mm with Shift; a burst of presses posts one request. Adding, removing and Fit grid send
  `POST /api/bins/layout` with **no** grid (the API sizes it to the placed pockets and centres
  the group); a drag sends the current grid so only the dragged tool moves; a turn fits again,
  since a turned pocket can need a wider bin. Every answer's `x-sporvaerk-placements` and
  `x-sporvaerk-grid` are what the plane draws next.
- Opening a stored tool card or a saved bin from **Home** opens that bin (`GET /api/bins?tool_id=`
  for a card, or the chosen row by id from **Saved bins**): with a stored row its grid, placements
  and options come back and the mesh is rebuilt from them; with none the tool starts alone at
  the centre, and nothing is written on open. Starting a brand-new bin is done from **Home**
  (**New bin** in the Home bar, or after checking tool cards) — there is no **New bin** button
  inside the bin view.
- The board saves itself: a traced tool's initial bin is stored immediately on handoff, and
  every later change is stored about 400 ms after it lands (`POST /api/bins` the first time,
  `PUT /api/bins/{id}` after) while the bar reports **saving… / saved / not saved**. Switching
  the active tool never changes which saved bin is being written. An unchanged board is not
  written again. Unticking or removing the last tool records one undoable history entry,
  deletes the stored row and clears the board (its channels too); the row is written again by
  the normal save path when the discard is undone.

Changing any option above re-posts the placed layout automatically: volume, triangle count, the
grid and watertightness are what the API answered, never computed in the browser.
**Download STL** saves the same mesh (drag to orbit, wheel to zoom in the 3D pane).

The same endpoint from the shell:

```bash
curl -sS -D - -o bin.stl -X POST \
  "http://127.0.0.1:8787/api/tools/1/bin?cutout_depth=20&cutout_chamfer=1&magnets=true&stacking_lip=true"
# x-sporvaerk-volume-mm3, -triangles, -watertight, -grid on the response

curl -sS -D - -o bin.stl -X POST -H 'content-type: application/json' \
  -d '{"grid_x":3,"grid_y":4,"placements":[{"tool_id":1,"x_mm":63,"y_mm":84,"rotation_deg":90}]}' \
  http://127.0.0.1:8787/api/bins/layout
# the same headers, plus -rotations, -placements (where each pocket landed) and -inset-mm
```

A bin is watertight when the header says `true`. A solid that is not watertight is a defect,
not a warning.

## 5. The JSON shapes

Everything is millimetres. Two frames, and this is the thing to keep straight:

- **The tool's frame** — the tool's own origin at its centre, y down on the page. Outlines
  and a tool's finger holes are in this frame.
- **The bin's layout frame** — from the bin's top-left corner, y down. Pockets, channels and
  the bin's options are in this frame.

`POST /api/tools` — create a tool (any field but `name` optional):

```json
{
  "name": "legacy-104x17",
  "thickness_mm": 20,
  "outline": [{"x": -52, "y": -8.5}, {"x": 52, "y": -8.5}, {"x": 52, "y": 8.5}, {"x": -52, "y": 8.5}],
  "smoothed": true,
  "smooth_level": 0.5,
  "finger_holes": []
}
```

`POST /api/tools/{id}/outline` — replace (or clear, with `[]`) a tool's outline. An outline
needs at least three points; one or two answers 409. This is what makes a bare tool bin-able.

`POST /api/tools/{id}/thickness-profile` — the stations along an axis, and the depth step:

```json
{ "stations": [{"u": 0, "thickness_mm": 33}, {"u": 50, "thickness_mm": 13}], "step_mm": 0.1, "axis_deg": 0 }
```

The response carries the `depths` the core rule derived — the UI shows those, it does not
recompute them.

A **finger hole** (or a bin-level **channel**, the same object: `sporvaerk_core::Cut`):

```json
{ "x": 0, "y": 30, "radius": 8, "shape": "circle", "rotation": 0, "depth_override": null }
```

`shape` is one of `circle` (ball dish), `cylinder` (drill), `square`, `rectangle`,
`filleted_rectangle`, `stadium`, `rounded_square`. `radius` is the radius (half the side for
squares); `width` and `height` apply to the rectangular family and default to `2 × radius`;
`corner_radius` is the rounded square's plan radius (default 20 % of the short side);
`depth_override` is the hole's own cut depth, else the placement's, else the bin's
`cutout_depth`.

`POST /api/bins/generate` — the raw geometry endpoint: a `BinSpec` plus `pockets`:

```json
{
  "grid_x": 2, "grid_y": 1, "height_units": 4,
  "magnets": false, "stacking_lip": false,
  "cutout_depth": 20, "cutout_chamfer": 0,
  "pockets": [{"points": [{"x": 21, "y": 10}, {"x": 63, "y": 10}, {"x": 63, "y": 32}, {"x": 21, "y": 32}]}],
  "channels": []
}
```

`POST /api/bins/nest` — several stored tools into one bin:

```json
{ "tool_ids": [1, 2, 3], "height_units": 4, "magnets": true, "stacking_lip": true, "padding": 0 }
```

The response headers carry the grid and each tool's quarter turn (`x-sporvaerk-rotations:
1:0,2:0,3:0`), and a channel in the body is clamped into the wall keep-out before the cut.

`GET /health` → `{"status":"ok","tools":3}`.

The rename route: `POST /api/tools/{id}/name` with `{"name":"…"}` trims the name and answers
200 with the updated tool (blank name 409, unknown id 404; a trashed tool renames too).
The trash routes: `POST /api/tools/{id}/trash` and `POST /api/tools/{id}/restore` (204; an
unknown id is 404), `GET /api/tools?trash=1` (the trashed tools), `POST
/api/tools/trash/empty` → `{"purged":n}`, and `DELETE /api/tools/{id}` as the purge (the hard
delete, which prunes the tool's stored bins).

## 6. What to look at, and what a defect is

Bring a tool through the whole loop and judge the part, not the number:

1. **The outline is the tool.** Paste a rectangle 40 × 20 and a real traced outline; the
   panel's bounding box should match a caliper measurement within ~1 %.
2. **The bin is the auto-size.** A 40 × 20 pocket should auto-size to a 2×1 grid, a 104 mm
   long tool to 3×1, and the pocket must sit centred with ≥ 1 mm clearance per side.
3. **The solid is watertight.** `x-sporvaerk-watertight: true` on every generated bin. If a
   bin is not watertight, that is the defect.
4. **The lip and magnets** — with both on the wall rises by the lip profile (top at 32.4 mm
   for 4 height units) and every cell corner carries a magnet pocket.
5. **The bevel** — `cutout_chamfer` 1 mm should show a visible tapered top edge around the
   pocket, not a square shoulder.
6. **Finger holes and channels** — a `circle` is a ball dish (a scoop, not a drill); a
   `cylinder` is a drill; a channel cuts even when the bin holds no tools.
7. **The mesh in 3D** — no folds, no missing faces, no stray triangles; the STL downloads
   and opens in a slicer.

A defect is: a bin that is not watertight, a pocket off-centre by more than the clearance,
a volume that does not match a solid you can reason about, a UI field whose change does not
move the solid, or an error message that does not say which field was wrong.

## 7. What is not there yet

- **The Foam and Tray views are the current generators.** Home bar **Foam cut sheet**
  plans a 1:1 drawer foam panel from the tool library (printable SVG with the 22 mm check
  strip and both rulers, millimetre DXF with panel / pocket / label layers). Home bar
  **Gridfinity tray** plans a printable bin (smallest fitting cells, height units from the
  tool depth) with a watertight STL and per-pocket SVGs, and builds a shadow-foam sheet from
  that tray. There is no STEP export and no SolidCraft `.sc` design: the bin is built by
  this tree's own `sporvaerk-geom`.

- **The raw photo is not served back.** The Trace step shows the file you just uploaded from the
  browser; the corrected photo comes from `GET /api/traces/{id}/corrected`.
- **The caliper path scales the photo as-is** — no perspective correction on a measured length,
  unlike the paper path which rectifies the sheet.
- **The 3D view is a viewer, not an editor** — orbit, zoom and the view buttons, no editing.
- **No touch pinch-zoom** on the photo: the wheel and the buttons zoom, a one-finger drag pans.
- **Inserts and text labels** are not ported. A bin's grid is a whole number of 42 mm cells;
  a fractional `grid_x`/`grid_y` is refused with 409. The legacy Python generators
  (`outline2foam`, `outline2tray`, `tray2foam`) still live on `main` as the requirement
  record but are not needed on this branch.
- The finger-hole editor sets a hole's shape, its radius or width/height and its depth
  override; the hole's position is still the notch rule's (+ Add notch prefers a qualifying
  dip on the long edge, else the edge's midpoint). A channel's row sets its shape, width,
  height and depth override through the Board group, and the channel can be dragged on the 2D
  plane (clamped into the wall keep-out, arrow keys nudge it).

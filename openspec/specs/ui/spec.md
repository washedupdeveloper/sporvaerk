# ui Specification

## Purpose
The front end of sporvaerk: a Svelte 5 + Vite single-page app built to static assets and
served by the `sporvaerk` binary, which holds no domain rule of its own and is proven end
to end by the gate.

## Requirements

### Requirement: The UI is a static Svelte SPA served by the backend

The front end MUST be a Svelte 5 + TypeScript + Vite single-page app under `ui/` that builds
to static assets (`index.html` and `assets/`), with no Node process in production. The
flake MUST expose those assets as `packages.ui`, built with the pinned `nodejs_24` and
`pnpm_10` from a lockfile, as its own derivation.

#### Scenario: The build produces static assets

- **WHEN** `nix build .#ui` runs
- **THEN** the output contains `index.html` and `assets/*.js`, and the JS carries the app
  shell and the API URLs (`/api/tools`)

#### Scenario: The pure helpers are unit-tested

- **WHEN** `nix build .#checks.x86_64-linux.ui-tests` runs
- **THEN** vitest passes the station parser and depth formatter tests

### Requirement: The binary serves the UI with an SPA fallback

The backend MUST accept `--ui-dir DIR` (or `SPORVAERK_UI_DIR`). With it, `GET` of a path that
names a file in DIR returns that file with a content type; a navigation path (no dot) returns
`index.html`; `/api/*` paths never return HTML and an unknown one is a JSON 404; `..` path
segments are refused. Without the flag the binary serves the API only.

#### Scenario: An asset and a navigation are both served

- **WHEN** the packaged binary runs with `--ui-dir` and the client asks for `/` and its asset
- **THEN** `/` answers `text/html` and the asset answers with a JavaScript content type

#### Scenario: An unknown API path stays JSON

- **WHEN** the client asks for `/api/nope` on the UI-serving binary
- **THEN** the status is 404 and the body is JSON, not `index.html`

#### Scenario: Traversal is refused

- **WHEN** the client asks for a path containing `..`
- **THEN** the response is 400 or 404, never a file outside the UI directory

### Requirement: The UI holds no rule of its own

The UI MUST display pocket depths from the API response and MUST NOT re-implement the
`(t_max + t(u)) / 2` depth rule or the step quantisation in TypeScript.

#### Scenario: Depths come from the backend

- **WHEN** a profile is saved from the UI with station 0 at 33 mm and station 50 at 13 mm
  and step 2 mm
- **THEN** the UI shows the depths `34.0 / 24.0 mm` that the API returned

### Requirement: The UI is proven served by the gate

`checks.backend-smoke` MUST start the packaged binary with `--ui-dir` pointing at the built
UI and assert the page is served as `text/html`, a navigation path returns the app shell, and
an unknown API path is a JSON 404.

#### Scenario: The smoke check passes on the packaged binary

- **WHEN** `nix build .#checks.x86_64-linux.backend-smoke` runs
- **THEN** its PASS line names the UI served with SPA fallback and the JSON 404

### Requirement: A tool's outline can be attached from the UI

`POST /api/tools/{id}/outline` MUST store a traced outline (millimetres, the tool's own
frame) on a stored tool; `[]` clears it; one or two points MUST be refused with 409. The UI
MUST offer an outline box that parses JSON `{x, y}` / `[x, y]` / `{points}` or one "x y"
per line and saves it.

#### Scenario: A bare tool becomes bin-able from the UI

- **WHEN** a tool is created with no outline and then given a 40 × 20 outline
- **THEN** the outline is stored (4 points), `POST /api/tools/{id}/bin` answers a watertight
  `2x1` bin, and an outline of fewer than three points answers 409

#### Scenario: The parser refuses what it cannot read

- **WHEN** the outline box is given "broken", or two points, or a JSON point without numbers
- **THEN** the form reports the line or point that was wrong and saves nothing

### Requirement: The UI generates a bin and shows what the API proved

The UI MUST let the user generate the selected tool's bin with height units, cutout depth,
clearance, top chamfer, stacking lip and magnets; MUST show the volume, triangle count, grid
and watertightness from the response headers; MUST offer the STL for download; and MUST
render the same mesh in 3D. It MUST NOT compute any of those values itself.

#### Scenario: Generate, download and look at the bin

- **WHEN** a tool with an outline generates a bin
- **THEN** the panel shows the headers the API returned, the STL link downloads that mesh,
  and the 3D view draws it fitted to its bounding box

### Requirement: The UI ships sample outlines and a seeded demo path

The UI MUST carry the traced sample outlines (millimetres, the tool's frame) as fixtures for
the demo seed, and the flake MUST expose `nix run .#demo-seed` (posting them through the API)
and `nix run .#serve` (the binary with the built SPA, flags forwarded).

#### Scenario: Seed and serve

- **WHEN** `nix run .#serve -- --port P --db D` runs and `nix run .#demo-seed -- http://127.0.0.1:P` posts
- **THEN** `/health` reports 3 tools, each with its outline, and each builds a watertight bin

### Requirement: The trace step scales a photo two ways

The Trace step MUST offer two scale paths: four draggable paper corners with an A4 / Letter / A3 /
Tabloid choice seeded from the detected corners, and two draggable caliper handles with a
millimetre length field. Applying a scale MUST post to the matching endpoint (`/sheet` or
`/reference`), and the mm/px the UI shows MUST be the `mm_per_px` the API answered. A handle MUST
stay inside the photo.

#### Scenario: A handle cannot leave the photo

- **WHEN** a corner is dragged past an edge
- **THEN** the point is clamped to the photo's bounds

#### Scenario: The corners are sent top-left, top-right, bottom-right, bottom-left

- **WHEN** four corners are dragged in any order and the paper scale is applied
- **THEN** the posted quad is ordered TL, TR, BR, BL

#### Scenario: A caliper scale posts its two points and the typed length

- **WHEN** the caliper handles are dragged and a millimetre length is applied
- **THEN** the posted reference carries both points and that length, and the scale shown is the
  API's `mm_per_px`

### Requirement: The trace step overlays the chosen outline on the corrected photo

After a trace the UI MUST show the corrected photo with every candidate outline drawn at its
position in the sheet (origin plus points, holes as rings), and offer the picker only when the
trace answered more than one candidate, styled as a neutral selection (check mark, never the
accent). With none a line MUST say the model found nothing, and the overlay's viewBox MUST be
the corrected photo's size in millimetres as the API reported it.

#### Scenario: A ring is drawn at its origin

- **WHEN** a ring of relative points has origin O
- **THEN** every vertex of its SVG path is O plus the point

#### Scenario: The overlay's viewBox is the reported photo size

- **WHEN** the trace answers `photo_mm` [210, 297]
- **THEN** the overlay SVG's viewBox is `0 0 210 297`

#### Scenario: One candidate shows no picker

- **WHEN** a trace answers exactly one candidate
- **THEN** no candidate list and no "Pick the tool outline" label are in the document, and the
  candidate is picked without any list interaction

#### Scenario: Several candidates show a neutral picker

- **WHEN** a trace answers four candidates
- **THEN** the list shows four rows, and the picked row carries a check mark and a border that
  is not the accent colour

### Requirement: The 3D view matches the legacy bin preview

The 3D view MUST draw the bin centred and resting on a grid floor, rotated from the STL's z-up
frame, with a 30-degree edge overlay, a solid/edges toggle, Home / Top / Front / Right / Fit view
buttons, an axis gizmo, a hemisphere and a directional light, and orbit controls whose distance
limits scale with the model.

#### Scenario: The camera views are the legacy's angles

- **WHEN** a view button is pressed at fit distance d
- **THEN** Home sits at (0, 0.7d, 0.7d), Top (0, d, 0.01), Front (0, 0.01, d) and Right
  (d, 0.01, 0.01), and Fit keeps the current direction at the distance that fits the radius

#### Scenario: The orbit limits scale with the model

- **WHEN** the solid's bounding radius is r
- **THEN** the orbit minimum is 0.4r and the maximum is 8r, never below 1 mm

#### Scenario: The grid covers the model

- **WHEN** the solid's bounding radius is r
- **THEN** the grid is 10 mm cells with at least 30 divisions, growing to cover 4r

### Requirement: The trace step zooms and pans the photo

The Trace step MUST let the user zoom the uploaded photo about the cursor with the wheel, from
fit (100%) up to 800%, pan it by dragging, and reset to fit, with the current zoom shown as a
percentage. A drag anywhere but on a handle MUST pan at any zoom, keeping at least a quarter of the
frame covered by the photo. Zooming about a point MUST
leave the image point under it stationary.

#### Scenario: Zooming about the cursor keeps the image point under it still

- **WHEN** the photo is at 100% and the wheel zooms 2× about a point 150 × 200 CSS px from the
  frame's top-left of a 600 × 800 frame
- **THEN** the transform is `translate(-150px, -200px) scale(2)` and the image point under that
  position is unchanged

#### Scenario: The zoom is clamped to 100%–800%

- **WHEN** the user zooms out below fit, or in past the ceiling
- **THEN** the scale stops at 1 and 8 respectively, and at 100% the transform is the identity

#### Scenario: Panning keeps the photo in reach

- **WHEN** the view is dragged far off at any zoom
- **THEN** the transform stops while a quarter of the frame still shows the photo

#### Scenario: A handle drag does not pan the photo

- **WHEN** a press lands on a drag handle and moves
- **THEN** the handle follows the pointer and the view transform does not change

### Requirement: Handles keep their on-screen size under zoom and resolution

The drag handles and the outlining strokes in the trace editor MUST be drawn at a constant size
in CSS pixels: the same at every zoom level and for a photo of any pixel width.

#### Scenario: A handle is the same size at 100% and at 400%

- **WHEN** the view is zoomed to 400%
- **THEN** the handle's on-screen diameter is unchanged from 100%

#### Scenario: A low-resolution and a high-resolution photo look the same

- **WHEN** a 800 px wide photo and an 8000 px wide photo are shown in the same frame
- **THEN** a handle's image-pixel radius compensates so its drawn size is equal

#### Scenario: A corner is nudged one image pixel at a time

- **WHEN** a handle has focus and an arrow key is pressed
- **THEN** it moves exactly one image pixel in that direction, or ten with Shift held

### Requirement: The caliper scale shows its span

In the caliper scale path the step MUST show the distance the two handles currently cover in
image pixels, and MUST post the two points and the typed millimetre length to
`/reference` unchanged.

#### Scenario: The span is reported before applying

- **WHEN** the caliper handles sit 1200 image pixels apart
- **THEN** the panel reports that span in pixels beside the millimetre field

#### Scenario: The span does not decide the scale

- **WHEN** the user applies the caliper scale
- **THEN** the posted length is the millimetre value typed, and the scale shown is the API's
  `mm_per_px`, not a value computed in the browser

### Requirement: A trace's result is shown in the editor pane

After a trace the Trace step MUST show the corrected photo with the picked outline drawn over it, in the outline's own frame, without the user scrolling, and MUST let the user return to the scale view with its handles and zoom intact. The Scale section's summary MUST offer one view control labelled with where it goes, never a "Traced result" button; the canvas toolbar MUST NOT hold it. With several candidates the picker MUST sit in the controls column when the trace lands.

#### Scenario: The corrected photo with the outline is shown after a trace

- **WHEN** a trace answers one or more candidates
- **THEN** the editor pane shows the corrected photo with the picked outline drawn on it, and a
  single "Adjust the scale" control is present in the Scale section's summary with no button
  labelled "Traced result"

#### Scenario: The scale view comes back with its handles

- **WHEN** the user presses the "Adjust the scale" control in the Scale summary after a trace
- **THEN** the original photo with its handles, zoom and pan is shown again, the control reads
  "← Back to the traced result", the Scale section is open, and the trace result still exists

#### Scenario: The canvas toolbar holds only zoom after a trace

- **WHEN** a trace has answered and the result view is shown
- **THEN** the canvas toolbar holds the zoom controls only — no scale-mode pair and no view
  control — and the zoom cluster stays at the toolbar's right edge

#### Scenario: The candidate list is on screen with the image

- **WHEN** the trace lands with several candidates in a 1440 × 1000 window
- **THEN** the first candidate row is inside the viewport

#### Scenario: A new scale drops the stale result

- **WHEN** the user applies a sheet or caliper scale after a trace
- **THEN** the previous outline is cleared and the pane shows the original photo

### Requirement: The trace reports what it did

After a trace succeeds the Trace step MUST show beside the button the model used, the number of
candidates and the time the trace took, and MUST pick the largest candidate by default.

#### Scenario: The status names the model and the count

- **WHEN** a trace answers `n` outlines from model `m`
- **THEN** the status line names `m`, `n` candidates and a duration in seconds

#### Scenario: The largest candidate is picked

- **WHEN** a trace answers a 7.7 × 7.7 mm speck and a 96.1 × 138.2 mm tool
- **THEN** the tool is the picked candidate

#### Scenario: A failed trace shows the reason

- **WHEN** the trace request fails
- **THEN** the error is shown beside the button and no outline is drawn

### Requirement: One button scales and traces

There MUST be no separate apply-scale control. **Generate Traces**, shown for a front photo alone
as well as with sides, MUST post the paper or caliper scale and then trace with the chosen model.
A traced front MUST be scaled and traced again only when its scale points have moved, after asking
about any edits to its outline. The trace model MUST be chosen in the Trace section outside any
fold, and the choice kept in the browser. The trace MUST NOT start when the scale request itself
fails.

#### Scenario: One click after the corners

- **WHEN** four corners are set and Generate Traces is clicked
- **THEN** the scale is stored, the trace runs in the same action, and the candidate list, the
  mask and the outline appear

#### Scenario: A failed scale does not trace

- **WHEN** the scale request fails
- **THEN** the error is shown and no trace starts

### Requirement: The mask is drawn over the photo

The traced result view MUST lay the mask PNG over the corrected photo as a translucent accent
wash under the outline rings, and MUST offer a checkbox that hides and shows it.

#### Scenario: The mask overlay appears on the corrected photo

- **WHEN** a trace answers `mask_url`
- **THEN** the result view shows the corrected photo, the mask image over it, and the picked
  outline ring on top

#### Scenario: The mask can be hidden

- **WHEN** the show-the-mask checkbox is cleared
- **THEN** the mask image is removed from the view and the outline ring stays

### Requirement: Both the scale view and the traced result zoom and pan

The scale view and the traced result view MUST both zoom about the cursor and pan, keep
separate zoom and pan state so switching views is lossless, zoom by 1.15 per notch over 50 % to
2000 %, and pan at every zoom, below fit too.

#### Scenario: Zoom survives a tab switch

- **WHEN** the result view is zoomed to 162 % and the user presses "Adjust the scale" and then
  "← Back to the traced result"
- **THEN** the result view is still at 162 %, and the scale view has its own zoom untouched

#### Scenario: Zooming out below 100 % centres the photo

- **WHEN** the photo is zoomed to 50 %
- **THEN** it is centred in its frame rather than pinned to a corner

### Requirement: The trace step sets the outline's smoothing level

After a trace the Trace step MUST offer a smoothing slider over 0..1 (step 0.05, default 0.5)
and, when it is moved, MUST `POST /api/traces/{id}/smooth` with that level and replace the
drawn outlines with the answer. The slider MUST NOT re-run the trace model, and the outline a
tool is created from MUST be the outline at the level shown.

#### Scenario: Moving the slider redraws the outline at the new level

- **WHEN** the user moves the smoothing slider to 0.8 after a trace
- **THEN** the UI posts level 0.8 to `/smooth` and the drawn ring is the answer's outline at
  the same level

#### Scenario: The slider does not trace again

- **WHEN** the smoothing slider is moved
- **THEN** no `/trace` request is made and the model and candidate count in the status line
  are unchanged

#### Scenario: The slider starts at the level the trace used

- **WHEN** a trace answer carries `level` 0.5
- **THEN** the slider shows 0.5

### Requirement: The trace step can enforce symmetry on the outline

After a trace the Trace step MUST offer an "Enforce symmetry" checkbox (data-testid
`symmetrize`). Toggling it MUST `POST /api/traces/{id}/smooth` with the current level and the
new `symmetrize` value (no model re-run) and replace the drawn outlines with the answer. When
the answer carries a symmetry score the step MUST show it ("Symmetry 94.7 %"). The outline a
tool is created from MUST be the outline drawn at the shown smoothing level and symmetry
setting.

#### Scenario: Turning symmetry on redraws the outline symmetrically

- **WHEN** the user ticks Enforce symmetry after a trace
- **THEN** the UI posts `{level, symmetrize: true}` to `/smooth`, no `/trace` request is
  made, and the drawn ring is the answer's outline

#### Scenario: The score is shown when symmetry is on

- **WHEN** the answer carries `symmetry.score` 0.947
- **THEN** the step shows "Symmetry 94.7 %"

#### Scenario: Turning symmetry off restores the raw outline

- **WHEN** the user unticks Enforce symmetry
- **THEN** the UI posts `symmetrize: false` and the drawn outline is the unsymmetrised one

### Requirement: An edited outline becomes the tool

The stored tool MUST cut the edited ring: `POST /api/traces/{id}/to-tool` stores the session's
outline, which the edit replaced.

#### Scenario: The tool carries the edited ring

- **WHEN** a ring is edited, saved and turned into a tool
- **THEN** the tool's outline is the edited ring, point for point

### Requirement: The home page is the tool library

The Home step MUST list the stored tools as cards, each showing the outline, its name and one
meta line (size, point count, thickness), MUST let the user filter by name and sort, MUST open
the bin step for a card chosen, and MUST give each card a trash button top-right (muted at
rest, `--danger` on hover or focus) that moves the tool to the trash without opening the bin.
With no tools it MUST say so and point at the uploader.

#### Scenario: A stored tool is shown as a card and opens its bin

- **WHEN** the Home step opens with a stored tool that has an outline
- **THEN** its card draws the outline, its name and the size / point count / thickness line,
  and choosing it opens the bin step

#### Scenario: The filter narrows the cards by name

- **WHEN** the user types part of a tool's name in the filter
- **THEN** only the tools whose name contains it, case-insensitively, are shown, and a query
  that matches nothing says so

#### Scenario: A card's trash button does not open the bin

- **WHEN** the user presses the trash button on a card
- **THEN** the tool moves to the trash and the bin step is not opened

### Requirement: The home page's colours come from one token set

The UI's stylesheet MUST define its palette, type scale and radii as custom properties (an ink
base, a raised panel, a glass edge, one blue accent) and the components MUST read those
variables rather than literal colours.

#### Scenario: The bundle carries the token block

- **WHEN** `nix build .#checks.x86_64-linux.ui-build` runs
- **THEN** the built CSS contains `--accent: #3b9ece` and the bundle contains the Home copy

### Requirement: The home page only uploads the photo

The Home step MUST upload the dropped photo and open the Scale & trace step with the detected
paper corners seeded, and MUST NOT post a scale or a trace request until the user confirms the
scale.

#### Scenario: A photo lands on the scale step, untraced

- **WHEN** a photo of a tool on A4 paper is dropped on the Home uploader
- **THEN** the UI posts only the photo, opens the trace step on the paper corners view with the
  detected corners placed, and no `/sheet` or `/trace` request is made

#### Scenario: Confirming the corners posts the scale

- **WHEN** the user clicks Generate Traces
- **THEN** the UI posts `/sheet` with the corners, then `/trace`

### Requirement: A press near a point grabs that point, not the view

In the outline point editor a press within 16 CSS px of a vertex MUST grab that vertex and
MUST NOT pan the photo, whatever the zoom and whether or not the press landed on the drawn dot.
A vertex MUST win over any edge nearer than it. The drag MUST keep the offset at which the
vertex was grabbed, and MUST land one undo entry when the pointer is released.

#### Scenario: A drag pressed 7 px off the dot moves the point, not the photo

- **WHEN** the editor is on and the user presses 7 CSS px to the right of a point's centre and
  drags by (40, 25) CSS px in Edit mode
- **THEN** that point's centre ends 7 px left of the cursor and 0 px down (the grab offset) and
  the view transform does not change

#### Scenario: One drag is one undo step

- **WHEN** the user drags a point after any undo
- **THEN** the drag adds one history entry, the redo tail is gone, and one Ctrl+Z returns the
  point to where it was before the drag

### Requirement: The point editor acts on its keys from one shortcut table

While the outline point editor is on, the Trace step MUST bind one keyboard handler driven by
the table in `ui/src/lib/shortcuts.ts`, MUST ignore keys typed into a text field, and MUST act
on the point last pressed or focused, whatever element holds focus.

#### Scenario: A press selects the point the keyboard acts on

- **WHEN** the user presses inside a point's reach and then presses ArrowRight
- **THEN** that point moves 0.5 mm in x

### Requirement: Several points move and turn together

In Edit mode, Ctrl+A, Ctrl or Shift+click on a point, and Ctrl or Shift+drag on the photo MUST
select several points. A selection of two or more MUST show its box with a round turn handle:
dragging a selected point or inside the box MUST move them together, and dragging the handle MUST
turn them about the box's centre (Shift in 15° steps). Each drag MUST be one undo step. A click on
bare photo or Esc MUST clear the selection.

#### Scenario: The whole outline is lined up with the photo

- **WHEN** the user presses Ctrl+A, drags a point, then drags the round handle
- **THEN** every point moves by the drag, then turns about the middle of the box

### Requirement: The point editor's shortcuts map to its actions

`V` and `A` MUST select Edit mode, `X` Remove point, `Ctrl+A` MUST select every point, `Del` and
`Backspace` MUST remove the selected points, the arrows MUST nudge them 0.5 mm (2 mm with Shift),
`Ctrl+Z` MUST undo,
`Ctrl+Shift+Z` and `Ctrl+Y` MUST redo, `Esc` MUST close the shortcut list, else clear the
selection, else return to Edit mode, and `?` MUST show or hide the list.

#### Scenario: The mode keys switch mode

- **WHEN** the editor is on and the user presses `A`, then `X`, then `V`
- **THEN** the toolbar's Edit, Remove point and Edit buttons are active in that order

#### Scenario: The arrow keys and Delete act on the selected point

- **WHEN** the user presses inside a point's reach and presses ArrowRight, Shift+ArrowDown,
  then Delete
- **THEN** that point moves 0.5 mm in x, 2 mm in y, then it is removed
- **AND** a removal that would fall below `MIN_OUTLINE_POINTS` is refused with a message

#### Scenario: Undo and redo step through the point edits

- **WHEN** the user presses Ctrl+Z after two edits, then Ctrl+Shift+Z, then Ctrl+Y
- **THEN** the ring steps back one edit, forward one, back one and forward one, and the Undo
  and Redo buttons disable at the ends of the history

#### Scenario: The question mark shows the shortcut list

- **WHEN** the user presses `?` (Shift and `/` on a keyboard)
- **THEN** the list opens with a row per table entry, and `?` or Esc closes it

#### Scenario: Typing in a field is never a shortcut

- **WHEN** focus is in a text field and the user types `a` or `?`
- **THEN** the mode does not change and the list does not open

### Requirement: Pointer positions are measured from the wrap's content box

The trace step MUST map pointer positions and size its handles from the wrap's content box
(the border excluded), because the stage and its SVG sit inside that border.

#### Scenario: The border is excluded from the mapping

- **WHEN** the wrap is 792 × 1120 CSS px with a 1 px border
- **THEN** the box the mapping uses starts 1 px in from each edge and is 790 × 1118

### Requirement: The trace view is one workbench page

The trace view MUST render one page: the canvas in the centre and an inspector on the right,
with no numbered step bar, no Next control and no step heading. The header MUST carry exactly
one Back control and the Home · Trace stops.

#### Scenario: No wizard chrome on the trace view

- **WHEN** a photo has been uploaded and the trace view is shown
- **THEN** no Next button, no numbered step bar and no "Step 2" heading exist in the document,
  and exactly one back control is present in the header

#### Scenario: The inspector is the only control column

- **WHEN** the trace view is laid out at 1280 × 800
- **THEN** the document has no horizontal scrollbar and the canvas takes the width the
  inspector leaves

### Requirement: A collapsed inspector section keeps its resolved value

Each inspector section (Scale, Trace, Outline) MUST carry its resolved value in its summary so
a collapsed section still reports what it decided, and a section with no value yet MUST say so
in words.

#### Scenario: The Scale summary reports the sheet and rate

- **WHEN** a paper scale is confirmed and the Scale section is collapsed
- **THEN** its summary reads the sheet name and the millimetres per pixel the API returned

#### Scenario: The Trace summary reports the model and candidate count

- **WHEN** a trace has answered and the Trace section is collapsed
- **THEN** its summary reads the model name and the number of candidates

#### Scenario: The Outline summary reports the traced ring

- **WHEN** a trace has answered and the Outline section is collapsed
- **THEN** its summary reads the point count and the size in millimetres the API returned

#### Scenario: An unset Scale summary says so

- **WHEN** the photo has not been scaled yet
- **THEN** the Scale summary reads "not scaled yet"

### Requirement: The pages around the workbench stay reachable without the step bar

With no step bar, the app MUST still offer a way out of the bin view: the header brand MUST
return to the home library, and the bin view MUST offer a return to the trace workbench while
a photo is in play — the header's Back control when the trace was the view left behind.

#### Scenario: The brand returns home

- **WHEN** the user presses the header brand on the trace or bin view
- **THEN** the home library is shown

#### Scenario: The bin view returns to the trace

- **WHEN** a photo is in play and the user presses the header's Back control on the bin view
- **THEN** the trace workbench is shown again

### Requirement: A traced ring is edited in place the moment it is shown

Each vertex MUST be a draggable handle in the corrected photo's millimetres, sized in CSS
pixels, the moment a traced ring is shown: there is no Edit toggle and no Save control.

#### Scenario: The editor shows a handle per vertex

- **WHEN** a trace answers a 56-point ring
- **THEN** 56 handles are drawn at the ring's vertices with the zoom unchanged, and no Edit
  toggle or Save control exists in the document

#### Scenario: Dragging a point moves only that vertex

- **WHEN** the user drags outline point 3 by 2 mm in Edit mode
- **THEN** only vertex 3 differs from the traced ring and the drawn path goes through it

#### Scenario: Arrow keys and Delete act on a focused point

- **WHEN** a handle has focus and the user presses ArrowRight, then Delete
- **THEN** the vertex moves 0.5 mm in x (2 mm with Shift) and the next Delete removes it

### Requirement: The outline editor's dock offers every key in one centred row

The editor's controls MUST be a dock centred over the canvas: one row of buttons, each with an
icon, a label and its key badge visible without hovering, grouped modes / history / utility and
the active one lit. It MUST offer Edit, Remove point, Undo, Redo, Reset and ? (Keys), with Edit
the default mode, and refuse removal below `MIN_OUTLINE_POINTS`.

#### Scenario: The dock is one centred row with every key visible

- **WHEN** the editor is shown at 1280 × 800
- **THEN** one toolbar dock sits centred over the canvas (zero offset from the pane's centre),
  its six buttons share one row, each carries an icon, Edit shows the badges `V` and `A` and
  Remove point shows `X`, so no shortcut needs hovering to be discovered

#### Scenario: The mode keys light the dock's buttons

- **WHEN** the editor is shown and the user presses `X`, then `Escape`
- **THEN** the Remove point button is lit and pressed, then the Edit button is, and the buttons
  carry `aria-keyshortcuts` (`V`, `A`, `X`, `Control+Z`, `Control+Shift+Z`, `?`)

### Requirement: Every committed edit is stored without re-tracing

Every committed edit MUST `POST /api/traces/{id}/outline` with the ring in the candidate's frame
about 400 ms after it lands, with no model call, and make the picked candidate the saved ring.
The hint MUST report `saving…`, `saved` or `not saved`. A retrace, a smoothing change, a
symmetry flip or picking another candidate MUST clear the edit.

#### Scenario: An edit is stored without re-tracing

- **WHEN** the user drags a point and releases it
- **THEN** the UI posts the ring to `/api/traces/{id}/outline`, no `/trace` request is made,
  the hint reports `saved`, and the picked candidate shows the saved ring

#### Scenario: A burst of edits lands as one save

- **WHEN** the user presses ArrowRight four times in quick succession
- **THEN** one `/api/traces/{id}/outline` request is made carrying the final ring

#### Scenario: Edits do not survive a new answer

- **WHEN** the user changes the smoothing level or toggles symmetry
- **THEN** the drawn ring is the new answer's ring and the edit is cleared

### Requirement: Generate bin stores the ring and opens its bin in one click

With a picked outline, the inspector MUST offer one **Generate bin** control that stores the traced ring and typed name, thickness, and backend-default bin, then opens and saves the bin with only the new tool ticked and active. Pending edits MUST be flushed first; leftover Home selections MUST NOT enter the bin. Without a picked outline, the control MUST NOT appear.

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

### Requirement: The bin view is a 2D layout beside the 3D solid

The bin view MUST render two panes side by side: a 2D plane of the bin on the left, drawing the
grid, every placed tool's pocket outline and a drag and a quarter-turn handle, and the 3D view of
the generated mesh on the right. Dragging a tool or turning it MUST post the new placement to
`/api/bins/layout` and replace the 3D mesh with the answer. The volume, triangle count, grid and
watertightness MUST be the `x-sporvaerk-*` header values, never computed in the UI.

#### Scenario: The bin opens on the placed tool

- **WHEN** a tool's bin is generated
- **THEN** the left pane shows the bin grid and that tool's pocket at its placed centre, and the
  right pane shows the mesh the API answered

#### Scenario: A drag moves the pocket and the mesh follows

- **WHEN** the user drags a placed tool 10 mm right in the 2D plane and releases it
- **THEN** the UI posts the new centre to `/api/bins/layout` and the 3D view shows the new mesh

#### Scenario: A quarter turn rotates the pocket

- **WHEN** the user drags the rotate handle a quarter of the way round
- **THEN** the placement's rotation goes up by 90 degrees, is posted, and the drawn pocket and
  the 3D mesh both show the turned tool

### Requirement: Several tools share the layout plane

The board MUST list placements and count. **Tools** MUST list the bin's own tools (those on the board, and any taken off since the bin was opened), each once with a − number + count of its copies; every other outline tool (at least three points) MUST wait behind **Import scanned tools**, a searchable pick list that adds one copy of each chosen tool; Board MUST have no + <name> chips. Raising the count MUST add and auto-fit; lowering it MUST remove the newest copy. Clicking a row MUST place an unplaced tool and activate it for per-tool settings, with distinct active and ticked states. An empty board MUST show the placeholder and delete its stored bin by id.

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

### Requirement: An added tool fits the grid and a drag keeps it

Adding, removing or pressing Fit grid MUST omit `grid_x`/`grid_y` so the API sizes the grid to
the placed pockets. A drag MUST name the current grid so every placement is honoured as sent. A
quarter turn MUST fit, because a turned pocket can need a wider bin.

#### Scenario: A drag moves only the dragged tool

- **WHEN** the user drags one of two placed tools
- **THEN** one request is made naming the grid, and the other tool's placement is unchanged

#### Scenario: A turn fits a wider grid

- **WHEN** a 95 × 138 pocket at rotation 0 is turned 90 in a 126 mm wide bin
- **THEN** the request carries no grid and the answered grid is wide enough to hold it

### Requirement: The plane draws where the API put the pockets

After every answer the plane MUST take the placements from `x-sporvaerk-placements` and the
grid from `x-sporvaerk-grid`, and clamp drags and turns with `x-sporvaerk-inset-mm`. The
interior keep-out MUST be drawn. A stale answer MUST NOT replace a newer board.

#### Scenario: The answered placements are drawn

- **WHEN** a fit answer carries `x-sporvaerk-placements` shifted from what was posted
- **THEN** the plane draws the pockets at the answered centres, not the posted ones

#### Scenario: The keep-out is visible

- **WHEN** a bin with a stacking lip answers `x-sporvaerk-inset-mm` 2.6
- **THEN** the plane draws the interior keep-out 2.6 mm inside the floor and clamps to it

### Requirement: Each placed tool carries its own handles

A lone selected item's box MUST turn with it, with its turn handle above the box's own top and
the resize handle at its corner; a box round several items stays upright. While an item turns
or resizes its whole outline MUST be drawn, past the walls too, until the bin refits. Dragging the turn handle MUST
turn the tool to any angle, snapping to the nearest quarter turn (0, 90, 180, 270 degrees)
within 2 degrees of it unless Shift or Ctrl is held, and MUST show the angle in degrees while the drag
runs. A click on the handle MUST NOT turn it.

#### Scenario: Only the selected tool carries a handle

- **WHEN** two tools are placed side by side and one is selected
- **THEN** the document has one `rotate-<id>`, on that tool

#### Scenario: A turn handle drags to any angle

- **WHEN** the user drags a placed tool's turn handle to 37 degrees from where it began
- **THEN** the placement's rotation is 37 degrees and the pocket is drawn turned by it

#### Scenario: A turn snaps inside the 7-degree window

- **WHEN** the dragged turn comes to 89 degrees
- **THEN** the rotation is 90 degrees; at 83 degrees it stays 83; with Shift held 83 becomes 90

#### Scenario: The turn reads out in degrees while dragging

- **WHEN** the user drags the turn handle
- **THEN** the plane shows the rotation in whole degrees (e.g. `90°`) until the pointer is released

#### Scenario: A click on the turn handle does nothing

- **WHEN** the user presses and releases the turn handle without moving
- **THEN** the tool's rotation is unchanged

### Requirement: A dropped tool snaps to the chosen step

The 2D plane's pill MUST offer a Snap select (Off, 1 mm, 5 mm). With a step chosen, a dropped
tool MUST have both axes snapped to that step and then clamped to the inset keep-out, so the
clamp wins at the wall. Snap Off MUST leave the released value free. A placement adopted from
`x-sporvaerk-placements` MUST NOT be snapped.

#### Scenario: A drop with 5 mm snap lands on the step

- **WHEN** Snap is 5 mm and the user drags a tool so its centre would land at 73.2, 86.4 mm
- **THEN** the posted placement is 75, 85 mm and the pocket is drawn there

#### Scenario: Snap Off leaves the value free

- **WHEN** Snap is Off and the user drops a tool at 67.84, 85.32 mm
- **THEN** the posted placement is 67.84, 85.32 mm

#### Scenario: The clamp has the last word at the wall

- **WHEN** a 5 mm snap puts a 95.2 mm wide tool past the interior's right edge
- **THEN** the posted centre is the keep-out's value for that tool, not the nearest
  multiple of 5

### Requirement: Arrow keys nudge the focused placed tool

With a placed tool's pocket focused, the arrow keys MUST move it 0.5 mm, or 2 mm with Shift,
in the board's y-down frame, clamped to the inset keep-out. A key that is not an arrow MUST
change nothing, and arrows typed into a text or number field MUST NOT move any tool.

#### Scenario: ArrowRight moves the tool 0.5 mm

- **WHEN** a tool at 67.84, 85.32 mm has focus and the user presses ArrowRight
- **THEN** its centre is 68.34, 85.32 mm and the pocket is redrawn there

#### Scenario: Shift doubles the step to 2 mm

- **WHEN** the user presses Shift+ArrowUp on a focused tool
- **THEN** its centre moves 2 mm in −y

#### Scenario: An input keeps its arrows

- **WHEN** the Height units field has focus and the user presses ArrowRight
- **THEN** no tool moves and no bin request is made

### Requirement: A nudge burst lands as one request

A burst of nudges MUST coalesce into one `keep` request about 300 ms after the last key. Any
other board action (drag, turn, add, remove, Fit grid) MUST flush the pending burst first.

#### Scenario: Five presses are one POST

- **WHEN** the user presses ArrowLeft five times quickly on a focused tool
- **THEN** one request naming the grid is made, its placement 2.5 mm left of where the burst
  started

#### Scenario: A drag flushes the burst

- **WHEN** a nudge is pending and the user drags the tool
- **THEN** the drag's own placement is posted, not the earlier burst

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

### Requirement: A board change is stored about 400 ms after it lands

A committed change MUST `POST /api/bins` the first time and `PUT /api/bins/{id}` afterwards,
about 400 ms after the last change. The board bar MUST report `saving…`, `saved` or `not saved`.
A board identical to the stored row MUST NOT be written again, and a stale write MUST be
dropped.

#### Scenario: A drag stores the board once

- **WHEN** the user drags a placed tool and waits
- **THEN** one `POST /api/bins` follows the layout answer, the bar reads `saved`, and a second
  drag sends `PUT` to the same id

#### Scenario: An unchanged board is not written

- **WHEN** a stored bin is opened and nothing is changed
- **THEN** no `POST` or `PUT` to `/api/bins` is made

### Requirement: One press edits: a point moves, the ring inserts

In Edit mode a press within 16 CSS px of a vertex MUST move that vertex, and otherwise a press
within 10 CSS px of the ring MUST insert a point at the closest point on the nearest edge and
drag it in the same gesture as one history entry and one save. Every edge midpoint MUST carry a
smaller green dot there, and a press on it MUST insert at that exact midpoint. A press farther
from the ring MUST pan the view. Remove mode MUST cut only on a vertex press.

#### Scenario: A press on the ring inserts and drags in one gesture

- **WHEN** the user presses the middle of an edge in Edit mode and drags by (18, 18) CSS px
- **THEN** one point is added there and follows the pointer to where it is released, the ring
  holds one more point, one outline save is posted, and one undo restores the ring

#### Scenario: A press inside the pocket pans the view

- **WHEN** the user presses well inside the ring and drags
- **THEN** the view transform changes, the point count is unchanged and no outline save is made

#### Scenario: A press beside a vertex moves it instead of inserting

- **WHEN** the user presses 6 CSS px along the ring from a vertex in Edit mode
- **THEN** that vertex moves and the point count is unchanged

#### Scenario: A press on a midpoint dot inserts at the midpoint

- **WHEN** the user presses an edge midpoint dot
- **THEN** a point lands exactly at that midpoint, the count rises by one, one outline save is
  posted and one undo restores the ring

#### Scenario: A dot nearest a vertex still inserts at the dot

- **WHEN** the user presses a midpoint dot that sits closer to the press than any vertex
- **THEN** a point is inserted at that dot even though a vertex is inside its own reach

#### Scenario: Remove mode cuts only on a vertex press

- **WHEN** Remove mode is armed and the user presses a point
- **THEN** the point is removed; a press on an edge adds and removes nothing

### Requirement: The editor marks every edge midpoint in Edit mode

Every edge of the shown ring MUST carry a smaller suggestion dot at its midpoint while Edit mode
is armed — one per edge, 0.62 × the vertex radius, filled `#22c55e`, `pointer-events: none`, with
`data-testid="outline-midpoint-{k}"`. No dot MUST be drawn in Remove mode, and returning to Edit
MUST draw them again.

#### Scenario: A 49-point ring shows 49 dots

- **WHEN** a traced 49-point ring is shown in Edit mode
- **THEN** 49 midpoint dots exist, each at its edge's midpoint and smaller than a vertex node

#### Scenario: Remove mode draws no dots

- **WHEN** the user presses `X` and then `Esc`
- **THEN** the midpoint dots are gone in Remove mode and 49 are drawn again in Edit mode

### Requirement: The cursor names the action under the pointer

While the editor is on in Edit mode the wrap MUST show the grabbing hand over a vertex, the add
cursor (`copy`) over an edge midpoint dot or the ring, the plain arrow away from the ring, and
the closed hand (`grabbing`) while a drag runs. In Remove mode it MUST show `pointer` over a
vertex and the plain arrow elsewhere. The cursor MUST come from the same hit test a press uses,
and `pointerleave` MUST clear it.

#### Scenario: The cursor follows the target under the pointer

- **WHEN** the pointer moves over a vertex, a midpoint dot, the ring and open space
- **THEN** the cursor reads `grab`, `copy`, `copy`, `default` in turn

#### Scenario: The cursor closes while dragging

- **WHEN** the user drags a vertex and releases it
- **THEN** the cursor is `grabbing` during the drag and `default` once off the ring

#### Scenario: Remove mode points at a vertex

- **WHEN** Remove mode is armed and the pointer is over a vertex, then over the ring
- **THEN** the cursor is `pointer`, then `default`

#### Scenario: Leaving the canvas clears the cursor

- **WHEN** the pointer leaves the canvas while over a vertex
- **THEN** the cursor is `default`

### Requirement: Every view offers a way back

The header MUST show one Back control on every view but home, labelled with its destination
(`← Back to home`, `← Back to the trace`, `← Back to the bin`), which MUST return to the view
last left behind and, with nothing behind it, to home. Beside it the Home · Trace · Bin stops
MUST jump straight to a view, the current one marked; the Trace stop MUST appear only while a
photo is in play. Home MUST show no Back control and no stops.

#### Scenario: Back returns to the view left behind

- **WHEN** the user goes from the trace workbench to a bin and presses Back
- **THEN** the workbench is shown again with its ring, and Back now reads `← Back to home`

#### Scenario: A library-opened bin goes back to home

- **WHEN** the user opens a stored tool from the home library and presses Back
- **THEN** the home library is shown

#### Scenario: The stops jump to a view

- **WHEN** the user is on the trace workbench and presses the Bin stop
- **THEN** the bin view is shown and the Bin stop is marked as the current view

#### Scenario: Home has no navigation chrome

- **WHEN** the home library is shown
- **THEN** no Back control and no stop indicator exist in the document

### Requirement: Navigation keeps the trace in play

Moving between views MUST NOT clear the photo, the trace session or the ring; only a new
upload replaces them. While a photo is in play and home is shown, home MUST offer a return to
the workbench.

#### Scenario: Going home keeps the ring

- **WHEN** the user presses the brand or Back on the trace workbench
- **THEN** home is shown with a return control and, pressed, the workbench still holds its ring

#### Scenario: A new upload replaces the old trace

- **WHEN** a photo is in play and the user uploads another photo
- **THEN** the new photo's trace replaces the previous one and home's return control is still
  offered

### Requirement: A tool card can be moved to the trash and the trash restored

Pressing a card's trash button MUST `POST /api/tools/{id}/trash` and remove the card from the
library, and the tools section MUST then offer `Trash (n)`. Opening the trash MUST list the
trashed tools with `Restore` and `Delete forever` per tool, and `Empty trash` MUST ask once
inline before purging. `← Library` MUST return to the library grid.

#### Scenario: Trashing a card moves it out of the library

- **WHEN** the user presses the trash button on a tool card
- **THEN** the card leaves the grid, the count drops by one and `Trash (1)` appears

#### Scenario: The trash panel restores a tool

- **WHEN** the user opens the trash and presses Restore on a tool
- **THEN** the trash is empty and the tool is back in the library with its card

#### Scenario: Empty trash confirms before it purges

- **WHEN** the user presses Empty trash and then Delete forever
- **THEN** the trashed tool is gone from the API and its stored bin is pruned with it

#### Scenario: Delete forever removes one tool

- **WHEN** the user presses Delete forever on one trashed tool
- **THEN** that tool is purged and the others stay in the trash

### Requirement: A tool is renamed inline from its library card

Clicking a card's name MUST turn it into a focused text field holding the current name with
the text selected, and MUST NOT open the bin; a click anywhere else on the card MUST still
open the bin. Enter MUST commit, Escape MUST cancel, and leaving the field MUST commit.

#### Scenario: Clicking a card's name edits it instead of opening the bin

- **WHEN** the user clicks a card's name
- **THEN** the name becomes a focused text field with the whole name selected and the bin step
  is not opened, while a click on the thumbnail or the meta line opens the bin step

#### Scenario: Enter commits a new name

- **WHEN** the user clicks a card's name, types a new name and presses Enter
- **THEN** the field closes, the card and the API show the trimmed new name, and the bin step
  was never opened

#### Scenario: Escape leaves the name alone

- **WHEN** the user clicks a card's name, changes the text and presses Escape
- **THEN** the field closes and the card shows the old name and nothing was posted

#### Scenario: A blank or unchanged name commits nothing

- **WHEN** the user clicks a card's name, clears the field or leaves it as it was, then presses
  Enter or leaves the field
- **THEN** the field closes, the old name stays and no request names a blank name

#### Scenario: Keys typed in the field do not open the tool

- **WHEN** the name field is open and the user types arrows or presses Enter inside it
- **THEN** the tool is not opened and the bin step is not shown

### Requirement: A renamed tool shows its new name everywhere

A committed rename MUST `POST /api/tools/{id}/name` and MUST show the new name on the card,
in the bin step's tool list and anywhere else the tool is named, without a reload; a failed
rename MUST leave the old name showing and report the error.

#### Scenario: The library and the bin aside follow a rename

- **WHEN** a tool is renamed from its card and then opened
- **THEN** the card and the bin step's tool list both name it by the new name, with no reload

### Requirement: The 3D edge overlay is rebuilt with its mesh

The 3D view MUST redraw its edge overlay from the mesh geometry it currently shows, so that
when the bin changes the lines match the new solid. No overlay from an earlier mesh MUST
remain in the scene.

#### Scenario: A resized bin redraws its edges

- **WHEN** the 3D view shows a bin and then receives a mesh for a different grid
- **THEN** the edge overlay's extent equals the new mesh's extent and no line lies outside it

#### Scenario: The mode toggle recolours the same overlay

- **WHEN** the user switches the view between solid and edges
- **THEN** the edge overlay keeps the current mesh's outline and takes the colour of the mode

#### Scenario: A replaced mesh leaves no old lines behind

- **WHEN** the bin is regenerated twice with different geometry
- **THEN** the scene holds one edge overlay, carrying the newest geometry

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

### Requirement: The 3D view's overlay effect never re-triggers itself

The 3D view MUST build its edge overlay only when the mesh geometry changes and MUST recolour
the existing overlay in place when only the view mode changes. Rendering the bin view — including
opening or closing the settings drawer — MUST NOT rebuild the overlay or abort with an update
loop, and the drawer toggle MUST complete without blocking on geometry work.

#### Scenario: A drawer toggle rebuilds nothing

- **WHEN** the user opens or closes the settings drawer while a bin is shown
- **THEN** the edge overlay is the same object, its geometry is untouched, and no update-depth
  error is raised

#### Scenario: A mode switch recolours without a rebuild

- **WHEN** the user switches the view between solid and edges
- **THEN** the overlay keeps its geometry and material objects and its colour moves to the new
  mode's colour

#### Scenario: A new mesh rebuilds the overlay once

- **WHEN** the bin is regenerated with different geometry
- **THEN** the overlay's extent equals the new mesh's extent and exactly one overlay is present

### Requirement: The trace step states the alignment

The Outline section MUST show one plain line: `long axis straightened by N°` (one decimal,
the absolute `aligned_deg`) when the angle is at least 0.05°, else `long axis already plumb`.
It MUST offer no control over the alignment.

#### Scenario: The note names the straightened angle

- **WHEN** a traced outline reports an `aligned_deg` of −3.4
- **THEN** the Outline section reads `long axis straightened by 3.4°`

#### Scenario: An already-plumb trace says so

- **WHEN** a traced outline reports `aligned_deg` 0 (or below 0.05)
- **THEN** the Outline section reads `long axis already plumb`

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

### Requirement: The layout plane's cursor names the action under the pointer

While the bin is not generating, the layout plane MUST show the grabbing hand (`grab`) over a
placed tool's pocket and `pointer` over its turn handle, `default`
elsewhere on the plane, and `grabbing` while a tool is dragged. While the bin generates the
cursor MUST be `default` (a press is ignored then). The cursor MUST come from the element the
pointer is over — the same markup a press hits — and leaving the plane MUST clear it.

#### Scenario: The cursor follows the element under the pointer

- **WHEN** the pointer moves over a pocket, its turn handle and open plane
- **THEN** the cursor reads `grab`, `pointer`, `default` in turn

#### Scenario: The cursor closes while dragging

- **WHEN** the user drags a placed tool and releases it
- **THEN** the cursor is `grabbing` while the drag runs and returns to the target's cursor
  after the release

#### Scenario: A generating bin promises nothing

- **WHEN** the bin is regenerating and the pointer is over a pocket
- **THEN** the cursor is `default`

#### Scenario: Leaving the plane clears the cursor

- **WHEN** the pointer leaves the plane while over a pocket
- **THEN** the cursor is `default`

### Requirement: A channel is drawn on the plane and can be dragged

The plane MUST draw every finger hole's footprint and give the picked one a rotation handle; picking a tool MUST NOT pick its holes. Dragging or nudging MUST move the hole, snapping on drop and clamping bin-owned holes to the keep-out. Arrows MUST nudge 0.5 mm (2 mm with Shift). Each edit MUST save to the current owner and rebuild the bin.

#### Scenario: A channel appears on the plane

- **WHEN** a board has one channel
- **THEN** the plane draws its rectangle at its centre, with `data-testid="channel-0"`, and the
  cursor over it is the grabbing hand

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

- **WHEN** the user selects a channel and presses Delete, or picks Remove from its menu
- **THEN** that channel is taken off the board and the bin is rebuilt without it

#### Scenario: A tool-owned finger hole is rotated and removed on the plane

- **WHEN** the user rotates a tool-owned hole using its turn handle and then picks Remove finger
  hole from its right-click menu
- **THEN** the new angle and subsequent removal are saved to the tool, rebuilding the bin after each edit

### Requirement: The drawer's parameters are sliders and switches that fill its width

The drawer MUST lay each group's parameters in a wrapping row that fills it before stacking.
Each numeric parameter MUST be a slider beside its typed field, carrying `data-testid`
`<field>-slider`: height units (1–20, step 1), cutout depth (5 mm to API's
`x-sporvaerk-max-depth-mm` ceiling, step 0.25), clearance (0–5 mm, step 0.05), top chamfer
(0–5 mm, step 0.25). Stacking lip and magnets MUST be `role="switch"` switches.

#### Scenario: A slider and its field hold one value

- **WHEN** the user drags the Height units slider to 6
- **THEN** the Height units field reads 6 and the Dimensions summary reads `6 u · grid fits on generate`

#### Scenario: The depth slider stops at the API's ceiling

- **WHEN** a bin answer carries `x-sporvaerk-max-depth-mm` 21.2500
- **THEN** the Cutout depth slider spans 5 to 21.25 mm, and typing 30 into its field leaves the field at 30 with the thumb clamped to 21.25

#### Scenario: A switch toggles a base option

- **WHEN** the user clicks the magnets switch
- **THEN** it is unchecked (`role="switch"`) and the Base summary reads `stacking lip · no magnets`

### Requirement: The drawer's text reads at 12 px or more

Every text in the bin drawer MUST render at 12 px or more — labels, summaries, chips, helper
lines, tooltips and buttons — reading the app.css `--text-xs`, `--text-sm` and `--text-md`
tokens (12, 13 and 14 px); section names MUST be 14 px and body text 13 px. The Cutout
summary MUST use the UI font with tabular numerals.

#### Scenario: Nothing in the drawer is smaller than 12 px

- **WHEN** the drawer is open
- **THEN** the smallest computed font size in it is 12 px, field labels, summaries and tooltips are 12 px, and section names are 14 px

#### Scenario: A parameter label carries its hint

- **WHEN** the user hovers or focuses the `?` beside a parameter
- **THEN** its tooltip names what the parameter does in one or two short sentences, e.g. clearance: `Space added around every tool outline so the tool drops in and lifts out. A larger gap needs a larger grid.`

### Requirement: The bin view fits one screen

The bin view MUST fit the viewport: at 1920 × 1080 the page MUST NOT scroll, the drawer and
both panes MUST end inside the viewport, and the panes MUST take the height the drawer
leaves. The 2D plane MUST scale the bin to fit its pane (letterboxed, never sized by the
bin's own aspect), and the drawer MUST keep scrolling inside itself.

#### Scenario: A 2x4 bin opens without a page scroll

- **WHEN** the bin view opens at 1920 x 1080 on a 2x4 bin
- **THEN** the document is no taller than the viewport, the 2D plane and the 3D view end above the fold, and the whole bin is drawn inside the plane

#### Scenario: A tall bin does not stretch the pane

- **WHEN** the bin is taller than its pane is wide
- **THEN** the 2D plane's SVG is the height of its pane, not the bin's aspect height, and the bin is drawn scaled to fit

### Requirement: A ? tip explains each drawer parameter

Each parameter in the bin drawer MUST show a `?` button beside its label (`aria-label`
`About <label>`) whose `role="tooltip"` text stays in the DOM and appears on hover or
keyboard focus. The tip MUST be 12 px, at most 15rem wide, and MUST NOT sit inside the
parameter's `<label>`, so pressing it neither focuses a field nor toggles a switch. The
Cutout group MUST show Clearance as a slider with no preset chips.

#### Scenario: The Clearance ? explains clearance

- **WHEN** the user hovers or focuses the `?` beside Clearance
- **THEN** a tooltip appears reading `Space added around every tool outline so the tool drops in and lifts out. A larger gap needs a larger grid.`

#### Scenario: The tip is readable without hovering

- **WHEN** the drawer is open and nothing is hovered
- **THEN** each tooltip is in the DOM with opacity 0, so a screen reader can read it

#### Scenario: Pressing a ? leaves its switch alone

- **WHEN** the user presses the `?` beside Magnets
- **THEN** the magnets switch stays as it was

#### Scenario: The clearance chips are gone

- **WHEN** the Cutout group is open
- **THEN** the drawer shows no Snug, Standard, Loose or Roomy button

### Requirement: Channels sit above the pockets

On the layout plane every channel MUST be drawn above the placed tools, so where a channel's
footprint overlaps a pocket a press grabs the channel, not the tool. The channel MUST keep
its footprint, and a tool outside every channel MUST still drag as before.

#### Scenario: A press on the overlap grabs the channel

- **WHEN** a channel's footprint covers a placed tool's pocket and the pointer presses there
- **THEN** the channel is the element under the pointer and the drag moves the channel, not the tool

#### Scenario: A tool outside the channel still drags

- **WHEN** the pointer presses the tool's pocket outside every channel
- **THEN** the drag moves the tool

### Requirement: A moved element can be reset to where it was

The plane MUST remember where every placed tool, channel and label was before its last move — a
drag, a turn, a resize or a burst of arrow nudges. R, or Reset position in the right-click menu,
MUST put the selected items back there and post the board; the menu item MUST be disabled when
nothing selected has moved. Only the selected items go back: if a tool's old spot has been taken
since, it MUST land in the nearest spot inside the walls that is clear of the other tools. Delete or Backspace, or Remove in the menu, MUST take the selected
items off the board. No key acts while a text field has focus. The canvas MUST NOT draw reset or
remove handles.

#### Scenario: A drag is undone by a reset

- **WHEN** the user drags a placed tool away, selects it and presses R
- **THEN** the tool returns to where it was before the drag and the board is posted

#### Scenario: A nudge burst is one move

- **WHEN** the user nudges a channel three times with the arrow keys and presses R
- **THEN** the channel returns to where it was before the first nudge

#### Scenario: A reset never stacks tools

- **WHEN** another tool now sits where the reset tool was
- **THEN** the reset tool lands beside it and the other tool does not move

#### Scenario: Delete removes the selection

- **WHEN** two tools are selected and the user presses Delete
- **THEN** both leave the board

### Requirement: A pill at the top of the 2D plane holds its tools

The 2D pane MUST show a centred toolbar, which folds away to one Tools button (kept in the browser), with Add Notch (C), Snap (G, Off, 1 mm and 5 mm), Alignment (on or off: guides and their snapping, kept in the browser), Grid (total: lines every 42 mm from the bin edge, numbered in mm; inside: the same from the margin's edge, with the margin written above; the Dimensions summary and size line state the same size as the view; kept in the browser; the numbers keep one size on screen and stay at the view's edge when zoomed). A dropped item MUST land flush with a grid or margin line within half a snap step, else a whole number of steps from where the grid starts, Recenter and Keyboard shortcuts (?). Add Notch MUST open a shape picker with the bin centre as its placement point. Selecting is the plane's normal state: pressing Add Notch again, Esc or V MUST close the picker. Key badges MUST show only while Alt is held; tooltips name the keys. The pill MUST use generic parts that take no bin state. The Board group MUST omit snap and placement controls.

#### Scenario: The pill sits centred over the plane

- **WHEN** the bin view opens
- **THEN** a toolbar labelled `Layout plane` is centred at the top of the 2D pane, and the drawer's Board group has no `snap-step` select and no finger-hole placement button

#### Scenario: Channel adds a scoop and is disabled without a grid

- **WHEN** the user presses Add Notch in the toolbar
- **THEN** the shape picker opens and choosing Channel places that shape at the bin centre
- **AND** the button is disabled without a grid

#### Scenario: Recenter fits the grid to the placed tools

- **WHEN** the user presses Recenter
- **THEN** the board is posted in the fit mode and the grid takes the tools' size

#### Scenario: The plane keys act

- **WHEN** focus is not in a field and the user presses C, G, V or ?
- **THEN** C opens the finger-hole shape picker, G toggles snap, V closes the picker and ? opens the shortcut list

#### Scenario: The key list names every plane key

- **WHEN** the user presses ? or the keyboard button
- **THEN** the list shows Select (V), Add Notch (C), Snap (G) and Keyboard shortcuts (?)

### Requirement: The plane's strokes keep one screen width

Every stroke on the 2D layout plane MUST be drawn at a fixed screen width, not scaled with
the pane: the pocket and channel outlines 1 px, the keep-out, floor and grid lines 1 px, the
handle strokes 1.5 px, and the dashed patterns in pixels. A wider pane MUST NOT thicken them.

#### Scenario: A wide pane keeps the outline thin

- **WHEN** the 2D pane is drawn at 1920 x 1080 and again at 3440 x 1440
- **THEN** the pocket outline and the channel outline are 1 px on screen at both sizes, though the millimetre scale doubles

#### Scenario: The dashes keep their rhythm

- **WHEN** a channel is drawn
- **THEN** its outline is dotted 1 px on, 3 px off at any pane size

### Requirement: A placed element's outline is a thin dotted line

On the 2D plane a placed tool's pocket and a channel MUST be outlined with a thin dotted
line: 1 px, 1 px on and 3 px off with round caps, in the element's colour at no more than
60% opacity. The pocket fill MUST stay light (at most 16% of its colour). Dragging MUST
still read: the dragged element's fill brightens.

#### Scenario: A pocket is a dotted hairline

- **WHEN** a tool is placed on the plane
- **THEN** its pocket outline is a 1 px dotted line in 55% accent, not a solid cyan stroke, and its fill is 16% accent

#### Scenario: A channel is a dotted hairline

- **WHEN** a channel is on the plane
- **THEN** its outline is a 1 px dotted line in 55% amber and its fill is 16% amber

#### Scenario: Dragging still reads

- **WHEN** the user drags a pocket
- **THEN** its fill brightens to 30% and the pocket is marked dragging

### Requirement: The plane's focus mark is its own dotted outline

Clicking or focusing a pocket, a channel or a handle on the 2D plane MUST NOT show the
browser's default focus ring. Keyboard focus MUST show through the element's own outline: the
focused pocket or channel at its full-strength dotted stroke, a focused handle with a 2.5 px
ring.

#### Scenario: A clicked element shows no browser box

- **WHEN** the user clicks a placed tool or a channel
- **THEN** no focus box is drawn around it, and its outline stays the dotted hairline

#### Scenario: Keyboard focus reads through the outline

- **WHEN** the pocket or a channel has keyboard focus
- **THEN** its dotted outline takes the full colour (accent for a pocket, amber for a channel) and no browser box is drawn

#### Scenario: A focused handle brightens its ring

- **WHEN** a turn handle has keyboard focus
- **THEN** its ring stroke is 2.5 px and no browser box is drawn

### Requirement: A tool's box can be redefined, and each change is a version

The Tool group MUST show the tool inside its box and offer Turn in box (-180 to 180°, step 0.1),
As it lies, Save box and Straighten, and a right click on a placed tool MUST offer a way there.
Saving or straightening MUST turn the outline and its holes into a new version of the tool, keeping
the old one, and MUST leave the tool where it lies on the plane. Straighten MUST report the angle to
one decimal or that the long axis is already plumb. A bin MUST stay on the version it uses until
the user picks another under Version in this bin; lists and imports MUST show each tool once, at
its newest version.

#### Scenario: A box saved from how the tool lies

- **WHEN** a placed tool is turned on the plane, As it lies is pressed and then Save box
- **THEN** a new version is used in this bin, its box is upright and the tool has not moved

#### Scenario: Straighten turns the long axis plumb

- **WHEN** the user presses Straighten on an outline whose long axis is 0.8° off
- **THEN** the API turns the outline by the plumb angle and the note reads `long axis straightened by 0.8°`

#### Scenario: An already-plumb outline is left alone

- **WHEN** the outline's long axis is already plumb
- **THEN** the API answers 0° and the note reads `long axis already plumb`

#### Scenario: Changing the outline rotation starts fresh history

- **WHEN** the user turns the stored outline or Straighten changes its angle
- **THEN** Undo and Redo are disabled until a new edit is made

### Requirement: The 2D plane zooms and pans

The 2D layout plane MUST zoom with the wheel about the cursor (50% to 2000%, the trace
editor's range) and with −/+/Fit buttons stepping about the centre, showing the percentage; a
drag on the floor MUST pan, clamped to the bin. A pocket, channel or handle MUST still be hit
where it is drawn at any zoom, and handles MUST keep their on-screen size. A new grid MUST
return to the fit view.

#### Scenario: The wheel zooms about the cursor

- **WHEN** the user scrolls over the plane
- **THEN** the view zooms about the cursor and the readout shows the percentage

#### Scenario: The floor drags the view

- **WHEN** the user drags the floor
- **THEN** the view pans, clamped to the bin, and the cursor shows grabbing

#### Scenario: The buttons step the zoom

- **WHEN** the user presses +, − or Fit
- **THEN** the view steps about the centre and Fit returns to 100%

#### Scenario: A pocket is still hit at a zoom

- **WHEN** a pocket is dragged at 200%
- **THEN** the placement follows the pointer in millimetres

#### Scenario: A new grid returns to fit

- **WHEN** the bin's grid changes
- **THEN** the zoom returns to 100%

### Requirement: A bin's outer margin is a slider that bounds the plane

The Dimensions group MUST carry an **Outer margin** slider (1 to 20 mm in 0.5 mm steps, default
5 mm) with a "?" tip, its summary MUST name the margin, and the 2D plane's dotted interior MUST
draw at the margin (the larger of the API's last `x-sporvaerk-inset-mm` and the slider's
value). Changing the slider MUST pull every placed tool and channel inside the new margin and
rebuild the bin; the margin MUST be stored with the bin and restored on reload.

#### Scenario: The margin slider moves the dotted line

- **WHEN** the user sets the margin to 12 mm on a 2 × 5 bin
- **THEN** the dotted keep-out sits at x 12, y 12, 60 × 186 mm, the summary reads
  `4 u · margin 12 mm · 2×5 · 84 × 210 mm`, and the bin is rebuilt and saved

#### Scenario: Raising the margin pulls elements inside

- **WHEN** a placed tool sits 2 mm from the edge and the margin is raised to 12 mm
- **THEN** the API answers its centre pulled inside the margin and the plane draws it there

#### Scenario: The margin is kept with the bin

- **WHEN** the user reloads the stored bin
- **THEN** the slider reads the margin the bin was saved with

### Requirement: The plane draws the ring the cut makes

The layout plane MUST draw the interior keep-out from the interior rectangle the API reports
(`x-sporvaerk-interior-mm`), not a rect re-derived in the UI. A placed tool MUST be drawn as
the ring the API cut for it (`/api/bins/layout?rings=1`), moved to the preview placement and
clipped to the keep-out; a channel as its footprint at the centre the API clamped. A ring
wholly outside draws nothing.

#### Scenario: The keep-out is the API's interior

- **WHEN** the API answers `x-sporvaerk-interior-mm` `5.2500:5.2500:78.7500:204.7500`
- **THEN** the dotted keep-out rect is drawn at x 5.25, y 5.25, 73.5 x 199.5

#### Scenario: A pocket larger than the interior is drawn clipped

- **WHEN** a 201.8 mm tool sits in a 2 x 5 bin at margin 5
- **THEN** no drawn point lies outside the interior and the pocket's top and bottom lie on the keep-out

#### Scenario: A pocket is drawn grown by its clearance

- **WHEN** a 7 mm wide neck is placed with clearance 5
- **THEN** the drawn ring is 17 mm wide there, not the 7 mm outline

#### Scenario: A channel is drawn as its footprint

- **WHEN** a 40 x 12 stadium channel is added at the bin centre
- **THEN** the plane draws a rounded ring of about 449 mm2 and no rectangle

#### Scenario: A ring wholly outside the interior draws nothing

- **WHEN** a ring lies entirely outside the interior
- **THEN** the plane draws no path for it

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
  tool (or removes it on the plane)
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

- **WHEN** the user opens a saved bin from Home's Bins tab
- **THEN** the bin view loads that stored row by its id only, and reports an error if that id
  is missing rather than opening another bin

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

### Requirement: Each tool in the drawer's Tools group carries its trace

Every row of the drawer's Tools group MUST draw the tool's outline as a small trace beside
its name (the `ToolThumb` the home view uses, fitted to the outline's bounding box with a
10 % pad and stroked at 1.1 px on screen), and MUST still name the tool and its thickness.

#### Scenario: A tool's row shows its trace

- **WHEN** the drawer lists a tool with an outline
- **THEN** its row draws the outline in a 36 px square beside the name at a 1.1 px stroke, and
  the name and thickness read as before

### Requirement: The plane draws each tool's margin band and stops a drag at it

The layout plane MUST draw each tool's margin band — the ring the API reports for it, dashed
and under the pocket — and MUST NOT let a dragged tool enter another tool's band: a preview
placement whose band overlaps another tool's band MUST be refused, keeping the last valid
preview.

#### Scenario: A tool's margin band is drawn

- **WHEN** the API reports a margin ring for a placed tool
- **THEN** the plane draws it as `margin-<tool>` under the pocket, dashed and never a target

#### Scenario: A drag into another tool's band stops

- **WHEN** a tool is dragged so its band would overlap another tool's band
- **THEN** the preview stays at the last placement that did not, and the drop posts that one

#### Scenario: Touching bands count as overlapping

- **WHEN** two rings share an edge or a vertex, or one lies inside the other
- **THEN** `ringsOverlap` answers true

### Requirement: The tool margin is a millimetre slider in the Cutout group

The Cutout group's Advanced section MUST offer a **Tool margin** slider beside its typed field (0–10 mm, step
0.5, `data-testid` `tool-margin-slider`) bound to `padding` on `/api/bins/layout`,
`/api/tools/{id}/bin` and the stored bin. The Cutout summary MUST read `tool margin N mm`
when N is above zero and keep its three-part form at zero.

#### Scenario: The tool margin slider reaches the request

- **WHEN** the user drags the Tool margin slider to 2
- **THEN** the Tool margin field reads 2, the Cutout summary reads `20 mm deep · clearance 1 mm · no chamfer · tool margin 2 mm`, and the request body carries `"padding":2`

#### Scenario: A zero tool margin leaves the summary as it was

- **WHEN** the bin rebuilds with the tool margin at 0
- **THEN** the Cutout summary reads `20 mm deep · clearance 1 mm · no chamfer` and the request body carries `"padding":0`

### Requirement: A channel row pins it to a placed tool

Every channel row MUST offer a **Pinned to** select (`data-testid` `channel-pin`) listing
`nothing` and the tools on the board. Choosing a tool MUST set `pinned_to` on that channel and
post the board; moving or turning the tool MUST carry the pinned channels in the board before
it is posted, and taking the tool off the board MUST free its channels.

#### Scenario: A channel is pinned and rides its tool

- **WHEN** the user pins a channel to a placed tool and drags the tool 10 mm
- **THEN** the channel's centre moves 10 mm with it and the posted board carries the pin

#### Scenario: Removing the tool frees the channel

- **WHEN** the user removes a tool that has a pinned channel
- **THEN** the channel stays on the board with its pin cleared

### Requirement: Shift constrains a drag and drags snap into line

Dragging a tool MUST lock the move to its dominant axis while Shift is held. A dragged tool,
group, bin finger hole or label MUST line up with the other objects' notable lines — the other
tools' centres, pocket edges and handles, the channels' and labels' centres and the bin's
interior edges and centre — and a resize MUST match another item's width or height, unless Alt
is held. The snap MUST be gentle (about 1 mm on a small bin) and draw a guide per snapped line.
Turning MUST snap to 15 degree steps on Shift and to another tool's angle or a quarter turn on
Ctrl.

#### Scenario: Shift locks a drag to one axis

- **WHEN** a tool is dragged 20 mm right and 4 mm down with Shift held
- **THEN** it moves only in x

#### Scenario: A drag lines two tools' handles up

- **WHEN** the dragged tool's handle is within 1 mm of another tool's handle's y
- **THEN** the drag snaps to that y and a horizontal guide is drawn at it

#### Scenario: A resize matches another tool's height

- **WHEN** a resized tool's height comes within 1 mm of another tool's
- **THEN** it takes that height and guides mark both edges

#### Scenario: Alt moves freely

- **WHEN** a tool is dragged with Alt held
- **THEN** it does not snap and no guide is drawn

#### Scenario: A turn snaps to 15 degree steps on Shift

- **WHEN** the user turns a tool with Shift held
- **THEN** the angle lands on a multiple of 15 degrees

### Requirement: The alignment guide is a visible line over the plane

While a drag or a turn is snapping, the plane MUST draw the line it snaps to over everything
else: a bright dashed thin line with a soft glow, spanning the bin interior, one per snapped
axis. Shift's locked axis MUST show its line too, and the line MUST clear when the drag ends.

#### Scenario: A snap draws the line on top

- **WHEN** a drag snaps a tool to another tool's centre line
- **THEN** a dashed line with a glow is drawn over the pockets at that coordinate

#### Scenario: Shift shows the locked line

- **WHEN** a Shift drag locks the move to one axis
- **THEN** the line at the locked coordinate is drawn

#### Scenario: The line clears on release

- **WHEN** the pointer is released
- **THEN** no guide line remains

### Requirement: Labels are edited in the drawer and dragged on the plane

The drawer MUST offer a **Labels** group with add and remove, and per label a text field, a
**Sans**/**Serif** select, a **Raised**/**Engraved** select, and size, depth and rotation
fields. The plane MUST draw each label's text at its anchor and rotation; a drag MUST lock to
the dominant axis on Shift and snap to other objects' lines unless Alt is held, drawing a
guide.

#### Scenario: A label is added and edited

- **WHEN** the user presses Add label and types a text
- **THEN** the board carries the label and saves it

#### Scenario: A label drags with the alignment keys

- **WHEN** a label is dragged near another object's centre line
- **THEN** it snaps to that line and draws a guide

### Requirement: A label turns on the plane with its own handle

The plane MUST draw a rotate handle above a selected label. Dragging it MUST turn the label about its
anchor — Shift snaps to 15 degree steps, Ctrl to another tool's or label's angle, a free drag
snaps near a quarter turn — and a click MUST NOT turn it. The turn MUST be posted to the
board.

#### Scenario: A label turns from its handle

- **WHEN** the label handle is dragged with Shift held
- **THEN** the label's rotation lands on a multiple of 15 degrees and the board is saved

#### Scenario: A click on the label handle does nothing

- **WHEN** the label handle is clicked without dragging
- **THEN** the label's rotation is unchanged

### Requirement: Extra photos are added while tracing

The trace step MUST offer, under "Photos (additional sides)", optional photos of the tool beside the
one being traced: the left and right sides together, and behind "More angles (advanced)" the back,
top and bottom. They MUST be saved with the tool when its bin is generated. Traced side photos
MUST set its depth along the length and how its underside runs, taken from the face opposite the
one marked **Front** (the deeper answer where two sides disagree); traced top and bottom photos MUST
curve the floor across. The bin step MUST NOT offer photo uploads.

An added photo MUST only be uploaded: nothing is scaled or traced until asked. Each MUST offer
the front's two scales, its sheet's corners or a length measured with a caliper, placed in the left
pane. Looking at a photo there MUST qualify it: one **Generate Traces** control MUST trace every
looked-at photo not traced yet, with the points as shown, saying what it skips, and be disabled only
when none qualify, with the reason shown. A traced photo MUST only be traced again on request.
**Generate Traces** MUST scale each photo by its own method as it goes, cover the front too while it has no outline or its points have moved, and the front's strip
thumbnail MUST carry the same marks as the others. Traces MUST run one at a time, leaving
every other photo usable. Each side photo MUST carry a mark at its top left, on the
photo and on its strip thumbnail, with its own shape, colour and hover tip for: needs attention (not
opened yet, or no caliper length), ready, processing, generated and failed. A photo being processed
MUST also show its step and a progress bar. Removing or replacing a photo MUST work at any point. Each photo MUST carry a red trash button at
its top right: one press fills it and a second deletes; with no second press it MUST reset after a
few seconds. A strip beside the photo, never over
it, MUST switch the left pane between the front and the other photos, where traced points are
edited as the front's are, each with its own undo steps. An edit to the side that sets the depth
MUST change the depth. The back outline changes nothing in the model.

A side photo MUST be rotatable and flippable in the left pane, its points moving with it. With side
photos added, the pane MUST mark the tool's **Top** on the front and on each side (and **Front** on
each side, movable to the other edge); the mark MUST
follow a turn or flip, and MUST be movable to another edge. Depth MUST be matched from the front's
Top to the side's Top. The top and bottom photos MUST name their edges **Front**, **Back**,
**Left** and **Right**, following a turn or flip and movable the same way.

#### Scenario: A side's points are corrected

- **WHEN** a left side photo is added, picked in the strip and one of its points is moved
- **THEN** the depth note follows, and picking the front shows the front outline as it was left

#### Scenario: A side photo sets the depth

- **WHEN** a side photo is added, looked at, traced and Generate bin is pressed
- **THEN** the new tool keeps the photo and its thickness profile comes from the side outline

### Requirement: The bin resizes to fit or keeps a fixed size

Dimensions MUST offer **Bin size**: **Resizes to fit** (the default), where adding, turning or
removing tools refits the grid, and **Fixed**, which keeps the grid through every change. The
grid width and length in cells MUST always be shown, and typing one MUST fix the bin at it. Only
those fields and Fit grid MUST change a fixed grid. The
choice MUST be kept with the bin.

#### Scenario: A turn in a fixed bin keeps the grid

- **WHEN** the bin is Fixed and a tool is turned
- **THEN** the request names the current grid

### Requirement: Collisions between tools can be switched off

The plane's pill MUST offer a **Collisions** toggle, on by default. On, a dragged tool stops at
another tool's margin band and the API keeps pockets apart. Off, tools MUST move freely over one
another and the pockets are cut where they were put. The choice MUST be kept with the bin, and
tools still stay inside the walls.

#### Scenario: A tool passes its neighbour

- **WHEN** Collisions is off and a middle tool is dragged onto its neighbour
- **THEN** it moves there and the neighbour stays put

### Requirement: Home lists saved bins first

The library's tabs MUST read **Bins**, **Tools**, **Trash** in that order and open on Bins. Each
saved bin MUST show a preview drawn from its stored layout.

#### Scenario: Home opens on the bins

- **WHEN** the home page is shown
- **THEN** the Bins tab is selected and each bin card shows its pockets from above

### Requirement: A tool opens on its own page, not on a bin

Opening a tool from the library MUST show its outline and, when it was made from a kept trace,
the traced photo, and MUST NOT open or create a bin. **Make an updated version** MUST trace the
same photo again in the trace step, offering the next name (`knife` → `knife v2`); generating its
bin creates the new tool and leaves the old one as it was.

#### Scenario: A tool is opened from the library

- **WHEN** the user clicks a tool card
- **THEN** the tool page is shown and no bin request is made

### Requirement: The floor's cross sections are tuned from a crosshair

The traced front and the tool page MUST offer a **Cross section (+)** panel: the outline (on its
photo where one is at hand) with a crosshair that can be moved and turned, and the floor's section
along each of its two lines, first as the photos give it. The user MUST be able to drag, add and
remove points, set a point's rise in mm and make its turn sharp or smooth, and go back to the best
guess. The panel MUST offer **As traced**, listed first and the default wherever the side or end
photos were traced (straight lines through every point traced on their lower edge), or
**Smoothed** (the traced edge's bumps evened out, in a curve), and the saved tool keeps the traced
points so the choice can be made later. Each section is drawn to one scale in mm with rules, can be zoomed and panned,
and Add point puts the new point at the line's end. In the trace step the side photo (along) and
the end photo (across) MUST show behind the sections, lined up, with a slider to fade them out. The sections are saved with the tool and the pocket floor and STL follow them.

#### Scenario: A point is raised and saved

- **WHEN** a point is added to the section along the tool, set to 12 mm and saved
- **THEN** the tool keeps the section and a bin built from it has a floor 12 mm higher there

### Requirement: A saved bin keeps a tool that has left the library

A tool moved to the trash, or deleted for good while a saved bin holds it, MUST stay usable in
that bin: drawn, selectable, moved and built, named as in the trash or deleted, and never offered
for import. It leaves the bin only when removed there, and Undo MUST bring it back.

#### Scenario: A trashed tool is removed and undone

- **WHEN** a bin holding a trashed tool is opened, the tool is removed and Undo is pressed
- **THEN** the tool is on the board again and the bin saves with it

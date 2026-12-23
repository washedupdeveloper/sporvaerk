# Running Tracefinity with sporvaerk

Tracefinity turns a top-down photo of tools on calibration paper into traced outlines, a tool
library, and Gridfinity bins. This flake builds it from source at tag `0.12.0` and runs it on
loopback from the WSL2 NixOS guest. The program is presented as **sporvaerk**: the HTML title,
the header brand, the setup and login copy and the unreachable-server notice all say sporvaerk
(internal names — storage keys, the drag MIME type, download file names and the upstream docs
URL — keep the tracefinity name so saved state keeps working). The header mark and browser tab
icon are the sporvaerk wrench logo: the icons in `assets/logo/` (`favicon.ico`, `favicon-32.png`,
`icon-96.png`, `apple-touch-icon.png`) are copied into the built frontend's `public/`, and the
original supplied artwork is kept as `assets/logo/logo-source.jpg`.

## Start it

```bash
nix run .#tracefinity -- --data-dir ~/sporvaerk-data --port 3000
```

The launcher prints `serving http://127.0.0.1:3000` when nginx is listening. Open that URL from
Windows (WSL2 forwards loopback) and the tool library is there: the launcher runs with
`AUTH_MODE=native` unless the environment says otherwise, so set `AUTH_MODE=open` for a local
run without a login (see "No login (open auth)" below). State goes to `--data-dir` (default
`${XDG_DATA_HOME:-~/.local/share}/sporvaerk`):

```
storage/   tool library, sessions, exports (JSON; no database; users.json only in native mode)
.u2net/    model weights seeded from the pinned derivations (u2netp, isnet, birefnet-lite)
numba/     numba cache
home/      HOME for the processes
app/       writable copy of the Next.js server
nginx/     generated config and temp directories
```

`--help` prints usage and touches nothing. Ctrl-C stops all three processes (uvicorn on
127.0.0.1:8000, Next on 127.0.0.1:3001, nginx on `--port`).

## Tracers

The packaged tracer set is `birefnet-lite` (the default: BiRefNet Lite, the most capable
local model that runs on CPU, better on shiny metal, ~3.6 s, ~13 GB RAM) followed by `isnet`
(IS-Net, the fast fallback, ~0.8 s, ~2 GB RAM). Tracefinity's primary tracer is the first
id in `TRACERS`: the tracer a request without a `tracer` field uses, the one the UI
preselects, and the one `GET /api/api-keys` reports as `provider_label`. Both run on CPU
with ONNX Runtime — upstream supports only CPU or CUDA, and the RX 9070 XT has no CUDA path
here. `inspyrenet` is not packaged (it needs torch and `transparent-background`, neither in
this closure). Remote tracers (Gemini, fal, Replicate) are not configured; no API keys are
read.

Model weights are fixed-output derivations, so the first trace needs no network. The pin is
checked against upstream's md5 table in `nix/tracefinity.nix`.

## Photo fidelity on the way in

The photo is not compressed in the browser or needlessly on the server. The file picked in the
file dialog is appended to the upload form as it is (`lib/api.ts` `uploadImage`; `api.test.ts`
asserts the very `File` object arrives — no canvas re-encode). The server stores an upload
byte-for-byte when it needs no normalisation: upright, no capture crop, and its long edge
within **4096 px** (a 12 MP phone photo is 4032 px wide, so it is kept at its own size; the mask
model still reads at most 2048 px of it). When a re-encode is unavoidable (EXIF orientation
baked into the pixels, a capture crop, downscaling, HEIC -> JPEG) the JPEG is written at
quality 95 with 4:4:4 chroma — no subsampling. The corner-corrected photo, which every
measurement is taken from, is stored as PNG (lossless) whatever the upload was.

At every step of a session the sidebar's **Choose another photo** button picks a different
file: it uploads and opens the new session in its place, carrying the station and the
save-and-new loop over. On a session that already has outlines it asks first — **Replace
photo** / **Keep this photo** — because the outlines stay with the old session.

## Scaling without paper (point-to-point)

The corners step can scale a photo without calibration paper: choose **Measure** beside
**Paper corners**, drag the two handles onto the ends of a length you know (a ruler held
beside the tool, or the tool's own overall length from calipers), type that length in
millimetres and press Continue. `mm/px = length / pixels between the handles`; the upload is
used as-is (no warp) and everything traced afterwards is scaled by that number. The pair must
be at least 5 px apart (the page refuses sooner, the server answers 400). A straight dashed axis guide
runs from the tool's back to its tip along its long axis, so you can see the line the pair will
sit on. A dragged handle snaps onto the tool's outer edge when it comes within 14 screen px; a
handle dropped farther away stays where you put it. The tip and back — the two points where the
axis meets the tool's centre line across it — have their own targets with a 24 px reach and win
over the rim, so a tip-to-back measurement lands on the extreme ends on one straight line; hold
**Shift** while dragging to constrain the pair to a 45 degree ray (the drawing-app/CAD gesture). The same snap applies to the thickness dialog's reference and
thickness handles. Two premises have to
hold: the length lies **in the plane of what is measured** (a sheet under a standing tool is
at a different depth: 10 mm off-plane at 30 cm reads +-0.3 mm), and the camera is roughly
square-on (a 5 deg tilt under-reads 9.5 mm as 9.46 mm). The paper-corner path is unchanged and
can still be chosen instead afterwards, because the original upload is kept; a session records
which scale was used (`scale_mode`: `paper` or `reference`).

## Thickness from a side photo

Open a tool and use the **Side profile** card (top right): **Measure from side photo** opens the
thickness dialog. Photograph the tool standing on its edge, the whole tool in frame and the
camera square-on, then upload it. Give one known length on the tool — the outline's long side
is prefilled: drag the two handles onto its ends and press **Use this length** (the pair scales
the photo, `mm/px = length / pixels`, exactly as in the section above). The tracer then finds
the silhouette and places two thickness handles on the thickest part of the profile, the top
edge and the surface under it; drag them if the mask was off, then press **Save N mm**. The
number is the pixel distance between the handles times the photo's scale, rounded up to the
next 0.1 mm, and it is stored on the tool as `thickness_mm` together with the side session,
the reference pair and the handles, so it can be re-measured later. Side photos are sessions of
kind `side` and do not appear in the trace session list.

In the bin editor a tool with a measurement is cut to its thickness: the Depth field shows a
**Measured 9.5 mm** chip (and the placeholder shows that depth) instead of **Default**, and any
cutout drawn on the tool inherits the same default. Typing a depth still overrides both; the
generator's 5 mm minimum pocket and the maximum depth clamp always apply, so a 2 mm tool is
cut 5 mm deep.

The measurement also stores a **thickness profile**: the tool's thickness at 16 stations along
an axis, so a handle-shaped tool (33 mm grip, 13 mm bit holder) gets a stepped pocket floor
instead of one flat depth. The dialog's **Profile axis** selects **Along the tool's length**
(the outline's long axis) or **Across the tool** — the axis is a stored parameter, not an
assumption. **Depth step (mm)** is how coarse the levels are: 0.1 mm for a printer, 1–2 mm for
a foam knife's passes; every level rounds up to it. **Reverse the side photo** flips which end
of the tool the profile is read from. The Side profile card then reads out the result, e.g.
`2 depths 23.0–33.0 mm along the tool's length`.

The pocket floor follows `depth(u) = (t_max + t(u)) / 2`: the thickest station sits flush with
the top face and the floor rises under the thinner ones — for the Wera that is 33 mm under the
handle and 23 mm under the bit holder, 10 mm higher, so the thin end no longer sits in air. No
band is ever deeper than the tool's thickness, an explicit depth override caps every band, and
a tool with no profile is cut as one flat pocket exactly as before.

## The bin page

**Sidebar.** The settings sidebar (bin name, configurator, dimensions, placed tools,
Export) is 280 px wide and collapses to a thin rail with the button at its top — the
canvas and the 3D preview take the space. The choice is remembered per browser. On a narrow
window the 3D preview moves under the canvas instead of beside it.

**Next step.** The flow strip above the library names the current step (Tools → Layout →
3D → Export) and, beside it, the single next action: add a tool, arrange the layout, wait
for the save, or export.

**Help on hover.** Options that carry a caveat have a small `?` beside them — hover it or
tab to it to read what the option does and when to change it. The configurator's sliders and
toggles, the bin's Width / Depth / Height / Padding figures, the 3D preview and the flow
strip all explain themselves this way.

**Size on screen.** The panels scale with the window: the bin sidebar and the tool editor's
two floating columns are `clamp()` widths (narrow on a laptop, wide on a large monitor);
the editor's toolbar stays between the columns at any width; full-height pages use `dvh`
so they fill the visible viewport.

## Cutouts (pill, rounded square, sphere)

**Tool editor keys.** V Select, A Add point, X Remove point, P Pill, Q Rounded square,
O Sphere, N Finger notch, F Fill in, R / Shift+R rotate the whole outline 90°, Shift+H /
Shift+V flip it about its centre, Shift+A auto-orients it to the smallest bounding box,
G snap, Delete or Backspace removes the selected cutout, Esc deselects and `?` opens the
list. Every key is the same handler as its toolbar button and is shown on that button (a
kbd chip beside the label, the key at the end of its tooltip). Keys are ignored in a text
field. The cutout menu lists the finger notch too and notes that a cutout can sit anywhere
on the tool — drag it out from the edge or the middle of the canvas. With a pill cutout
selected, the **Use recommended · 40 × 24 mm** button snaps its length and thickness back
to the standard finger notch.

**Recommended cutout sizes.** Every default cutout size is a recommendation sized to the
hand that uses it, and the UI says so:

| Cutout | Default | Sized from |
| --- | --- | --- |
| Pill (finger slot) | 40 × 24 mm | the median adult hand: index 15.2 mm, middle 15.4 mm wide (50th percentile) + ~4 mm glove = ~19.5 mm, so 24 mm leaves ~4 mm to spare; still clears a 95th-percentile finger with a glove |
| Finger notch (pinch notch) | 44 × 26 mm | the median adult hand: thumb 16.4 mm + index 15.2 mm side by side = 31.6 mm, 44 mm with clearance for a glove |
| Channel | 60 × 26 mm | the same 26 mm thickness as the pinch notch (median finger ~15 mm + glove); 60 mm bridges a pocket edge |
| Sphere (ball dish) | 30 mm | a fingertip — the opening is ~28–30 mm, well over the ~15 mm median finger with a glove |
| Rounded square | 20 × 20 mm | nothing in particular — the general-purpose cutout |

The numbers come from the 50th-percentile (median) column of the hand table in *J. Eng.
Design & Technology* (Vol. 19 No. 2, 2019): index 15.16 mm, middle 15.36 mm, thumb 16.41 mm
wide. The 95th percentile (17.75 / 18.28 / 18.83 mm) is checked to still fit a glove.

The cutout menu shows these sizes and their titles say what they fit; the selected cutout's
panel offers **Use recommended · <size>** with the same explanation behind a `?`. A tool
with no cutout yet opens with a one-time coach offering the recommended finger notch (Add
it, or Not now — it does not come back). Nothing is locked: drag for any size or type exact
numbers in the panel.

**Floating panels.** The tool editor page's cards sit in two columns: the breadcrumb and the
Projects card on the left, the Side profile card on the right. The selected cutout's
parameter panel opens in the right column under Side profile, so the panels stack and never
cover each other or the toolbar.

The tool editor's cutout menu offers three shapes, all placed by dragging:

- **Pill** — the finger slot (a stadium, 40 x 24 mm by default): press at one end and
  drag to the other; the length and the angle come from the drag, the thickness is 24 mm.
  (`width` is the overall length, `height` the diameter of the rounded ends.) The 24 mm
  thickness is taken from the median adult finger (index 15.2 mm, middle 15.4 mm, 50th
  percentile) plus a work glove (~+4 mm) — about 19.5 mm, so ~4 mm to spare, and it still
  clears a 95th-percentile finger (18.3 mm) with a glove and hooks a bare finger; the
  parameters let you size it to your own hand.
- **Rounded square** — a rounded-corner pocket (20 x 20 mm by default, corner radius a fifth
  of the short side): press at a corner and drag to the opposite one.
- **Sphere** — a ball dish (15 mm radius by default): press on one edge and drag to the
  other; the drag is the diameter.

Nothing is drawn on the press: the draft cutout appears from the drag (past 2 mm) and is
exactly the size the release places. A press released without a drag (under 2 mm) is a click
and places the default size at that point. The cutout is committed when the button is
released, and the click that follows a release does not add a second one. In Select mode a
cutout moves by dragging, resizes from its handles and — for the pill and the rounded square
— rotates from the handle above it. The handles are a small fixed size (6 px corner grips, a
10 px rotation button) whatever the zoom or window size.

**Cutouts in the bin view.** In the bin editor each finger hole is its own body: click it
to select it (its parameter panel shows its depth field beside the typed sizes and the toolbar
a **Remove cutout** button) — the cutout
stays selected after the press is released, so its handles are there to resize and rotate it,
and only a click on the empty canvas clears the selection — drag it to
move just that cutout — the tool outline and the other cutouts stay put, and the move snaps
to the grid when Snap is on. Padding applies to the tool outlines, not to a cutout's
position — it stops at the same limits as a tool outline: the wall keep-out (inset +
clearance + padding) on every side and the padding gap to every other tool, never its own
tool's outline (a pinch notch straddles that by design). Moving the tool carries its cutouts
with it, and the drag stops when the outline or one of its cutouts reaches a limit first; a
cutout that has been moved
independently keeps its new place when the tool moves.

**Resize and rotate a cutout in the bin.** A selected cutout shows its handles: four
corner grips and a rotate handle on a stem for a pill, rounded square, square or rectangle —
one edge grip for a circle or sphere, plus a rotate handle on a square. A corner drag resizes
it with the opposite corner pinned; the rotate handle turns it with the same 7 degree
quarter-turn magnet as the tool editor (hold Shift to turn freely). Both stop at the limits:
a resize stops growing where the wall keep-out or another tool's padding is reached, and a
turn that would cross a limit is not applied. The same parameters can be typed: a selected
cutout (or channel) opens a small parameter panel at the right edge — Length and Thickness
for a pill, Width and Height for the rounded square (plus Corner), Side for a square, Radius
for a sphere, Rotation for the rectangular shapes and, for a tool's cutout, its Depth into the
bin (empty inherits the tool's thickness or the bin's cutout depth, with a **Default** chip and
a reset). Type a value and press Enter; it is
floored and clamped like the grips, keeping the cutout's centre where it is.

**Finger channels (several tools, one slot).** A channel is a finger slot that belongs to
the bin rather than to a tool, so it can run across a row of pockets. In the bin editor press
**Channel**: a 60 × 26 mm pill is added at the bin's centre and selected. Select it, drag it
over the pockets it should serve, resize it with its corner grips or turn it with its rotate
handle — it is edited exactly like a tool's cutout, held only by the wall limit: a channel
may cross the tool outlines it joins, and since it cuts to the same depth as the pockets it
turns them into one slot (the finger reaches every tool along it). Its Depth field sets its
own cutout depth; **Remove cutout**
deletes only the channel. Channels are saved with the bin, survive edits to any tool and are
cut into the STL at the pocket depth. With a cutout chamfer set, the channel's top edge is
chamfered like the finger holes (clamped to its own depth). A channel is held inside the bin
wall like a cutout: the wall keep-out stops its drag and its resize whatever state it starts
in (one that sticks out after the grid shrank is dragged back in, never further out), it
counts towards the auto-size grid, and its cut and chamfer are clipped to the bin interior so
they can never breach the wall. **Nest tools** and **Optimise layout** keep the channels too:
when a layout packs the tools into a smaller grid, every channel is pulled back inside the
wall keep-out (`inset + clearance + padding`) of the new grid. A bin with no tools is cut with
its channels too.
(Tracefinity has no foam / DXF export: foam cut sheets come from the planner's `outline2tray`
-> `tray2foam` flow, which never sees a bin or a channel.)

**Text labels.** With **Text** click the bin to place a label, type it and press Enter. Select
a label and drag its box to move it — freely anywhere in the bin, across tool outlines too (a
label whose anchor lies inside a tool outline sits on the pocket floor, elsewhere on the bin
surface). The four corner handles turn it with the same 7 degree
quarter-turn magnet as the tools and cutouts (hold Shift to turn freely). While a handle is
held the angle shows in a badge beside the label, and the toolbar reads the rotation out with
a pair of 90 degree step buttons.

**Centred cutouts.** A cutout is placed as one cutout, its centre aligned to the tool's
centre line — the middle of the outline's bounding box, perpendicular to its longer side
(vertical for a wide tool, horizontal for a tall one); the position along the tool stays where
you put it. Dragging moves it alone and magnets its centre onto that line within 3 mm. Hold
**Shift** on release to keep the spot you dropped it at. For a mirrored pair of cutouts, turn
on **Mirror** (symmetric editing): cutouts are then mirrored across the mirror axis and move
as a pair.

**Finger notch** in the toolbar drops a 44 x 26 mm pinch notch (thumb and index pads side
by side: median thumb 16.4 mm + index 15.2 mm = 31.6 mm, 44 mm with clearance for a glove) straddling the middle of the tool's long
edge — the top edge for a wide or square outline, the left edge for a tall one, turned along
it — and selects it, ready to drag. Half the notch sits inside the outline and half outside,
where it opens the pocket wall; a notch placed fully inside the outline cuts nothing at pocket
depth. Its centre lies on the notch-symmetry axis, so the chip always makes one centred notch.
The Cutout menu still offers the three drawn shapes (a drawn pill is 40 x 24 mm by default).

A selected cutout has a **parameter panel** (right edge): Length and Thickness for the pill,
Width, Height and Corner radius for the rounded square, Radius for the sphere, Side for a
square, and Rotation for the rectangular shapes. Type a value and press Enter; it is
clamped like the drag handles and mirrored onto the partner when symmetric editing is on.

Rotation snaps to the quarter turns: dragging the rotation handle — or drawing the pill —
locks onto 0/90/180/270 degrees when it is within 7 degrees of one, the same magnet the bin
editor uses for tools; hold Shift while dragging for a free angle. Values typed in the
Rotation field are taken exactly.

Every cutout cuts to the bin's **Cutout Depth** (or the per-cutout Depth override). The pill
and the rounded square cut flat-bottomed pockets at that depth; the ball dish is lowered so
its bowl bottoms out on the same floor (`depth − radius` below the surface), so past the
radius the opening narrows, and the dish never goes deeper than the ball's diameter. Shapes
saved by older tools (cylinder, square, rectangle, filleted rectangle) keep generating as
before; they are only gone from the menu. The rotation handle now matches the generated cut —
a rotated cutout used to be cut mirrored relative to the canvas.

## No login (open auth)

Tracefinity's `AUTH_MODE=open` serves the single `default` storage namespace with no account
and no cookie; the UI never redirects to `/login` or `/setup` unless the mode is `native`. The
NixOS module described below defaults to `authMode = "open"`, so the workstation service has
no account at all. Tracefinity 0.12.0 has no mailer: in native mode the "email" is only a
normalised login key and recovery is an admin action, which is why a loopback single-user
service drops it.

```nix
services.sporvaerk.tracefinity.enable = true;
# authMode = "native";  # optional: bring back the email + password login
```

Switching an **existing** state directory to open needs its accounts removed first —
Tracefinity refuses to start in open mode while `users.json` holds accounts:

```sh
sudo systemctl stop sporvaerk-tracefinity
sudo rm /var/lib/tracefinity/storage/users.json /var/lib/tracefinity/storage/auth_tokens.json
sudo nixos-rebuild switch --flake ~/projects/phoenix#workstation
curl -s http://127.0.0.1:3000/api/auth/status   # {"mode":"open",...}
```

For a plain `nix run`, export `AUTH_MODE=open` in the environment before starting the launcher.
`src/outline2tray`'s e2e and the `e2e-tracefinity` check still run the launcher standalone in
native mode (its default) and exercise first-run setup.

## As a systemd service (phoenix)

The flake exports `nixosModules.tracefinity` (M7b). Phoenix carries the repository as a pinned
input (`github:washedupdeveloper/sporvaerk?ref=main`, `nixpkgs` followed) and enables the
option on `workstation`:

```nix
services.sporvaerk.tracefinity.enable = true;  # port = 3000, authMode = "open" by default
```

The unit `sporvaerk-tracefinity` runs as a dynamic user, keeps its state in
`/var/lib/tracefinity` (`StateDirectory=tracefinity`, where the launcher seeds the pinned model
weights on start), starts after `network.target`, and counts as started only when
`GET /health` answers 200 on `http://127.0.0.1:3000/health` (`ExecStartPost` polls for up to
120 s). Check it with:

```sh
systemctl is-active sporvaerk-tracefinity
curl -s http://127.0.0.1:3000/api/auth/status
```

The service's data dir differs from `nix run`'s default (`~/.local/share/sporvaerk`): a system
unit writes to the state directory systemd owns, not into a home directory.

## Verify it yourself

```bash
nix build .#checks.x86_64-linux.e2e-tracefinity -L   # boots, traces the fixture, saves, bins, stops
nix run .#tracefinity -- --help                      # usage, exit 0, nothing started
nix flake check --keep-going                          # the gate
```

The e2e check runs in the Nix sandbox with no network: it starts the launcher on a fresh state
dir, sets up an admin, uploads `tests/fixtures/a4-tool.jpg`, sets the paper corners, traces
with `isnet`, saves the tool, generates a bin, asserts the STL is watertight, refuses
`inspyrenet`, and asserts that SIGTERM to the launcher leaves no process behind.

## Refining a bin layout

The Clearance field in the bin sidebar has named presets under it: **Snug** (0.5 mm, a tuned
printer), **Standard** (1.0 mm, the default), **Loose** (2.0 mm, easy drop-in) and **Roomy**
(3.0 mm, foam or a rough printer). A click writes the value; the slider stays for anything in
between and the active preset is highlighted.

**Units.** The Dimensions card has an `mm | in` toggle: it changes how the readouts are
shown (Width, Depth, Height, padding and wall, and the bin size in the canvas footer) and is
remembered per browser. Values are stored in millimetres and every editable field stays in
millimetres — the toggle never rounds what goes into the model.

**Undo / Redo.** The bin editor keeps a history of the bin's state (placed tools, text
labels, bin config): Ctrl+Z undoes, Ctrl+Shift+Z or Ctrl+Y redoes (outside text fields), and
the two buttons beside the flow strip do the same. The tool editor's own history answers the
same three chords and ignores them while a field has focus. One drag is one undo step, and Add tool, Nest and
Optimise each make one; loading the bin starts a fresh history.

**Keyboard shortcuts.** With the canvas focused: **V** Select tool, **T** Text tool,
**C** add a finger channel, **G** snap to grid, **Delete** or **Backspace** removes the
selected tool, cutout or label, **R** / **Shift+R** turn the selection 90° clockwise /
counter-clockwise, the **arrow keys** nudge the selected tool, cutout or label 1 mm (Shift:
10 mm) stopping at the same wall keep-out and padding gap a drag meets, **Ctrl+D** duplicates
the selected tool, **Esc** clears the selection and **?** opens the full list (Ctrl+Z /
Ctrl+Shift+Z / Ctrl+Y undo and redo). Every shortcut is a
keystroke for the same handler as its toolbar button and is shown on that button — a small
kbd chip beside the label (Select `V`, Text `T`, Channel `C`, Snap `G`) and the key at the
end of its tooltip — so nothing is key-only. Keys are ignored while you are typing in a
field.

**Flow strip.** Above the library a thin strip reads **Tools › Layout › 3D › Export** with
each step ticked, highlighted or dimmed: Tools until the first tool is placed, Layout until
the STL exists, then Export once it does. It is a reading of the state — the bin stays freely
editable.

**Pocket depth per tool.** The Depth field of the selected tool or hole shows a `Default`
chip while it follows the bin's Cutout Depth, and a reset arrow once you have typed a value
of your own — the arrow returns to the bin default. The sidebar's **Tools** card lists every
placed tool with the same field, so a bin with a mix of inherited and overridden depths reads
at a glance.

Two helpers sit in the bin editor (upstream has neither; they come from
`patches/tracefinity-bin-layout.patch`):

- **Rotation snapping and readout.** Drag a corner rotate handle: the tool snaps to the
  nearest quarter turn (0°/90°/180°/270°) when the drag is within 7° of it, and the current
  angle is shown on the canvas while you drag. Hold **Shift** for a free angle. With a tool
  selected the toolbar shows its rotation in degrees and offers ±90° step buttons. The tool
  editor's polygon rotate handle snaps and reads out the same way.
- **Padding and Nest tools.** The sidebar's **Padding** slider (0–10 mm) is the solid
  material around each tool: the rib between two pockets, and the same padding from each
  pocket to the inner bin wall. It is **not** doubled between tools — two tools keep
  `padding` mm between their pockets, not `2 × padding` (each tool's keep-out halo is the
  pocket grown by half the padding, so the halos meet at the padding). Press **Nest tools**
  to let the server rotate the tools in quarter turns and slide them together into the
  smallest grid that keeps that padding; the result is saved like any other edit and can
  still be adjusted by hand.

  Auto-size sizes the grid to the layout's far extents plus the wall margin — it never
  moves the tools. A tool dropped against the padding boundary stays there, and dragging
  one tool leaves every other tool where it was.

  **Optimise layout** goes further than Nest: pick **Wide** or **Tall**, then press it and
  the server searches container sizes from the fewest grid cells up and keeps the smallest
  one the tools fit into with the current padding, clearance and wall inset — a wide
  container is at least as wide as tall and a tall one at least as tall as wide. Measured
  cases: three 100×100 / 100×50 / 50×50 mm tools that Nest leaves in a 4×4 (16 cells) bin
  optimise to 5×3 (15 cells); the 2101G + 4130 pair keeps the same cell counts as Nest but
  lets you choose 4×3 or 3×4 (padding 0), 5×3 or 3×5 (padding 2) and 5×4 or 4×5
  (clearance 5 / padding 5). The call is `POST /api/bins/{id}/optimise` with
  `{"padding": 2, "orientation": "wide"|"tall"}`.

A tool's finger holes are part of its keep-out in the layout: a dish or notch that reaches
past the outline is packed with it, so it keeps the same wall margin (`inset + clearance +
padding`) and the same outline gap (`2 × clearance + padding`) to another tool as the outline
does, and the grid grows to hold it — Nest tools and Optimise layout never push a cutout
through the wall. Auto-size and adding a tool measure the tool's outline and its cutouts
together, and the padding warning below counts a cutout in the wall margin or too close to
another tool as a violation.

The padding is also a constraint while you edit. The canvas draws each tool's pocket band
and keep-out halo and a dashed boundary the outline may not cross
(`inset + clearance + padding` from the bin edge); a drag stops at the padding limit; a gap
that breaks it (or a pocket closer to the wall than `inset + padding`) shows a warning
banner; and changing the Padding or Clearance slider re-packs the bin once if the new value
leaves a gap that breaks it. The Dimensions card shows the required numbers: `Padding
<pocket gap> mm · wall <pocket-to-edge> mm`.

The numbers are measured on the **cut pocket** — the outline after the generator's
smoothing plus the clearance — because smoothing moves the edge by up to ~1 mm. Nesting is
a greedy packer (largest tool first, 0/90/180/270, refined to 0.1 mm) on the backend
(`services/nesting.py`); the same call is `POST /api/bins/{id}/nest` with `{"padding": 2}`.
Measured on the 2101G + 4130 pair: padding 0 → 4×3 (12 cells, rotations 180°/0°), padding
1–3 mm → 5×3 (15 cells), against a 4×5 (20 cells) hand layout; at clearance 5 / padding 5
the generated STL pockets are 5.37 mm apart (the rib is the padding).

## Reach the UI from another device (phone, tablet, another computer)

The launcher binds nginx to `127.0.0.1` unless told otherwise, so by default only this machine
can open it. To serve the same network:

```sh
tracefinity --host 0.0.0.0            # nginx on every interface; uvicorn and Next stay on loopback
```

and open `http://<this machine's LAN address>:3000` on the phone. Under the NixOS module set

```nix
services.sporvaerk.tracefinity = {
  host = "0.0.0.0";
  authMode = "native";        # required: open mode is refused beyond loopback
  authSetupEnabled = false;   # required: /setup would let the first visitor claim admin
};
```

**The guards.** `host = "0.0.0.0"` (anything but `127.0.0.1`) is an eval-time assertion failure
while `authMode` is `open` or while `authSetupEnabled` is true: in open mode there is no login,
so the library, the photos and the STL exports would be readable and deletable by anyone on the
network, and an open `/setup` would let the first visitor own the account. Create the
administrator on `127.0.0.1` (`/setup`), then set `authSetupEnabled = false` and rebuild.

**The firewall** (once per machine, admin PowerShell). WSL's Hyper-V firewall blocks inbound
by default, and with mirrored networking the host firewall sees the packet too:

```powershell
New-NetFirewallRule -DisplayName "sporvaerk Tracefinity" -Direction Inbound `
  -Protocol TCP -LocalPort 3000 -Action Allow -RemoteAddress LocalSubnet
```

`LocalSubnet` keeps the rule to the LAN; if the network profile is Public that still applies
(do not scope the rule to Private). In NAT mode (not mirrored) add the port proxy Microsoft
documents: `netsh interface portproxy add v4tov4 listenport=3000 listenaddress=0.0.0.0
connectport=3000 connectaddress=(wsl hostname -I)`.

**On a phone the camera is the phone's own camera app.** Over plain HTTP the browser
withholds `getUserMedia` (it needs HTTPS or localhost), so the live preview cannot open.
Instead the uploader and the capture page offer **Take photo** -- a file input carrying
`capture="environment"` -- which opens the phone's camera app and uploads the shot as a
normal photo: it keeps its EXIF (so the camera distance check runs) and a photo station
still applies server-side. What still needs HTTPS or localhost is everything drawn on the
live frame: the preview itself, the capture-area overlay and **Skip to Save** from a frame
(on a phone the loop flow's Skip to Save takes the camera-app photo instead).

**Leave a gap of table around the sheet.** The corner detector drops a sheet whose box
comes close to the picture's border, and the phone's camera app has no preview to frame
against -- so a shot that fills the frame edge to edge loses its sheet: the corners step
then opens on a guess. When that happens it says so ("We couldn't find the paper in this
photo"): drag the four handles onto the paper's corners, or retake with a small gap of
table around the sheet (the phone capture page and the uploader on a phone both ask for
that gap before you shoot). **Redetect Corners** drops the notice once it finds the sheet.

## Back up and restore

Stop the launcher, copy `storage/` from the data dir. Restoring is copying it back. Editing
the JSON files while the service runs is overwritten by the in-memory stores.

## Notes

- **Tool names are manual (owner decision 2026-12-20).** `TOOL_LABEL_PROVIDER` stays `none`:
  traced polygons keep the generic `tool 1`, `tool 2` labels; rename them in the Tool editor
  before saving, or ask Hermes to name them from the photo. Upstream's optional automatic
  naming needs an external vision-LLM endpoint (Ollama `qwen3-vl:4b` or an OpenRouter-style
  API); it is not wired here — see `docs/usage-llm.md` for the measured spare.
- The bundled ONNX models (`isnet-general-use`, `birefnet-general-lite`, `u2netp` for paper
  corners) only draw masks; they cannot name anything.
- Upstream's UI pulls a Google Fonts stylesheet at page load; it falls back offline and no
  other non-model network request exists.
- Exports (STL/3MF) are pruned after 24 h by default (`STL_RETENTION_HOURS=0` keeps them).

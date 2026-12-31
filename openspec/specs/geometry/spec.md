# geometry Specification

## Purpose
The bin geometry engine: a Gridfinity shell (base units, wall, stacking lip, magnet holes)
with cut pockets and shaped-floor pockets, built with the pure-Rust manifold kernel and
served as a binary STL. Every rule is stated on its own terms; a cut is checked against the
volume of its own outline, not against an earlier implementation's output.

## Requirements

### Requirement: A bin is a Gridfinity shell with cut pockets

`sporvaerk-geom` MUST build a Gridfinity bin from a `BinSpec` and a list of pockets: base
units per grid cell, a wall body to `height_units × 7 mm`, an optional stacking lip, optional
magnet holes, and one cut pocket per outline at its resolved depth (an explicit override, else
the bin's cutout depth, floored at 5 mm and capped at `wall_top_z − 4.75 − 2`). The result
MUST be a valid manifold (`status` `NoError`) and its mesh watertight.

#### Scenario: The shell is a closed solid of the right extent

- **WHEN** a 2×1×4 bin is built with no magnets and no lip
- **THEN** its bounds are −41.75…41.75 × −20.75…20.75 × 0…28 mm, its volume is 93806.2671 mm³
  (±0.01 for the tessellation), and the mesh is watertight

#### Scenario: The lip and magnets dress the shell

- **WHEN** the same bin is built with the stacking lip and magnet holes
- **THEN** its top is at z = 32.4 mm, its volume is 94917.6416 mm³ (±0.05) and the mesh is
  watertight

#### Scenario: A flat pocket removes exactly its prism

- **WHEN** a 40 × 20 mm pocket at layout (42, 21) is cut at the 20 mm cutout depth
- **THEN** the pocket removes exactly 40·20·20 = 16000 mm³ (|diff| < 1e-6) and the mesh is
  watertight; the bin is 93806.2671 − 16000 = 77806.2671 mm³

#### Scenario: A depth override caps the pocket

- **WHEN** the same pocket carries a 10 mm depth override
- **THEN** it removes exactly 40·20·10 = 8000 mm³ (|diff| < 1e-6)

#### Scenario: A pocket cut is exact at any size and depth

- **WHEN** pockets of 42 × 22 and 20 × 10 mm are cut at 20, 10 and 5 mm
- **THEN** each removes exactly w·h·depth mm³ (|diff| < 1e-6): 18480, 9240, 4620 and 4000

### Requirement: A profiled pocket has a smooth floor

A pocket with a `DepthProfile` MUST be cut as one solid whose underside is a continuous mesh
(edges about 2 mm). The depth along the profile axis (negated in the solid's mirrored-y frame) is
a smooth curve through `min(ceiling, max(5, quantise((t_max + t)/2)))` at each station, which
never overshoots them. A profile whose deepest station is below the ceiling MUST keep its shape:
every station rises by the same amount so the deepest sits at the ceiling. With a `cross` shape the
floor also rises across the axis by the cross value's part of the outline's width there, never
above the 5 mm floor; the width ignores the end corners and the noise of a traced edge. A profile
that collapses to the flat depth with no cross shape MUST cut one flat pocket. The exported mesh
MUST be watertight, with no triangle collapsed at STL precision.

A profile may carry hand-tuned sections: `length` points (position 0–1, rise in mm, sharp or
smooth) replace the stations' floor, hanging from the deepest station, and `width` points (rise as
a part of the width) replace the `cross` strips. A smooth point joins its neighbours in a curve and
a sharp one is run into straight. With no stations at all the sections hang from the cut depth.
A shaped floor read from photos or sections turns up into the pocket's walls with a 3 mm radius,
met short of upright so the edge meshes cleanly; the walls stay upright, so the tool still drops in
from above. Along the axis it is evened out over 3 mm either way when the bin is built, which
removes a trace's small ridges and leaves the tool's saved points as they are.

#### Scenario: A 20 mm → 8 mm tool slopes

- **WHEN** the 40 × 20 mm pocket carries a profile along x with stations f = 0 at 20 mm and
  f = 1 at 8 mm, step 0.1 mm, t_max 20 mm
- **THEN** the depth runs 20 → 14 mm (the rule is `(t_max + t)/2`), mean 17 mm, the cut is
  40·20·17 = 13600 mm³ (±0.05) and the mesh is watertight

#### Scenario: Band rules are pure rules

- **WHEN** `sporvaerk-core::depth_bands` is given stations at 0, 50 and 100 mm with
  thicknesses 33, 13 and 13 mm at step 2 mm
- **THEN** two bands are produced: 34 mm from −25 to 25 mm and 24 mm from 25 to 125 mm

### Requirement: A pocket outline's winding is normalised after the y-mirror

The layout frame is y-down and the solid frame is y-up, so every pocket ring arrives with
flipped winding. Before the section is built under the Positive fill rule, the outer ring
MUST be counter-clockwise and each hole clockwise.

#### Scenario: Removing the normalisation breaks the pockets

- **WHEN** the winding normalisation is removed from `pocket_section`
- **THEN** the pocket tests fail (the section is empty and the bin keeps its uncut volume)

### Requirement: The API generates a bin as a binary STL

`POST /api/bins/generate` MUST accept a `BinSpec` plus `pockets`, build the solid and return
a binary STL (`content-type: model/stl`) with headers `x-sporvaerk-volume-mm3`,
`x-sporvaerk-triangles` and `x-sporvaerk-watertight`. A non-positive `grid_x`, `grid_y` or
`height_units` MUST be refused with 409. The STL MUST be exactly `84 + 50·n` bytes for `n`
triangles and carry a header naming `sporvaerk`.

#### Scenario: A generated bin is served as STL

- **WHEN** the API is asked for a 2×1×4 bin with a 40 × 20 mm pocket
- **THEN** the response is `model/stl`, watertight `true`, the volume is the bare bin less
  exactly 16000 mm³, and the body is a binary STL whose triangle count matches the header

#### Scenario: The packaged binary generates the same bin

- **WHEN** `checks.backend-smoke` posts the same spec to the packaged `sporvaerk` binary
- **THEN** the volume is 77806.2671 mm³ (±0.01), watertight is `true` and the STL size is
  `84 + 50·n`

### Requirement: A traced outline is smoothed before the clearance is grown

An outline MAY be smoothed: the ring reduced by Douglas-Peucker at `0.3 + level * 1.2` mm,
Chaikin-subdivided three times with corner influence bounded to 2 mm, then cleaned at
0.05 mm; the fit clearance MUST be grown after that, never before. The smoothing MUST be
selectable (default smoothed, level 0.5), a ring of 8 points or fewer MUST be left alone, and
an outline with smoothing off MUST keep its vertices exactly.

#### Scenario: Smoothing a rectangle gives a rounded sixteen-point ring

- **WHEN** the 40 × 20 outline is smoothed at level 0.5
- **THEN** the ring has 16 points, each corner replaced by a rounded arc

#### Scenario: A smoothed pocket cuts the area of its own polygon

- **WHEN** the 40 × 20 outline is placed in a 2×1×4 bin with the defaults (lip + magnets),
  clearance 1
- **THEN** the bin is smaller than the bare shell by the smoothed pocket's own area × 20 mm
  (±0.01) and the mesh is watertight

#### Scenario: Smoothing is a choice

- **WHEN** a tool is created with `smoothed: false`
- **THEN** its pocket is the exact 42 × 22 clearance-grown outline and the smoothed tool's bin
  is strictly larger (the rounded corners cut less)

#### Scenario: The tolerance follows the level, not the tool

- **WHEN** `smooth_epsilon` is evaluated at 0, 0.5, 1, −1 and 5
- **THEN** it is 0.3, 0.9, 1.5, 0.3 and 1.5 mm

#### Scenario: An unsmoothed outline keeps its vertices exactly

- **WHEN** a 20-point traced outline is prepared with smoothing off
- **THEN** the prepared ring is the same points, unreduced

### Requirement: Several tools nest into one bin the auto-size rule packs them into

`nest_placed_tools` MUST place each tool's pocket in the smallest grid the auto-size rule
allows: largest pocket first, the four quarter turns tried, contact positions and a 2 mm
lattice scanned, a 0.1 mm polish, the layout centred in the grid, and no two pockets closer
than the padding (a candidate is rejected when its footprint — the pocket grown by half the
padding — intersects a placed footprint). Results MUST come back in input order with the
quarter turn each was placed at.

#### Scenario: Two tools nest into a 3 × 1 grid

- **WHEN** two 40 × 20 outlines (clearance 1, padding 0, inset 1.6) are nested
- **THEN** the grid is 3 × 1, both tools are at rotation 0, and their pockets span
  63.005..105.005 and 20.995..62.995 mm in x and 10..32 mm in y

#### Scenario: Padding is honoured

- **WHEN** the same tools are nested with 2 mm padding
- **THEN** each pocket grown by 1 mm still does not intersect the other

#### Scenario: Every pocket stays inside the grid

- **WHEN** three 40 × 20 tools are nested
- **THEN** every pocket vertex lies inside the grid and no result is missing

#### Scenario: The smallest cell count wins

- **WHEN** one 60 × 12 tool is nested
- **THEN** it stays at rotation 0 in a 2 × 1 grid (a turn would not reduce the cell count)

### Requirement: The API nests stored tools into one bin

`POST /api/bins/nest` MUST accept a list of stored tool ids and the bin options, nest their
outlines, build the bin and return a binary STL with `x-sporvaerk-grid` and
`x-sporvaerk-rotations`. An empty list or a tool without an outline MUST be refused with 409.

#### Scenario: Two stored tools nest into a 3 × 1 bin

- **WHEN** two stored 40 × 20 outlined tools are nested
- **THEN** the response is `model/stl`, grid `3x1`, rotations `a:0,b:0`, watertight, with a
  binary STL body

#### Scenario: Nothing to nest is refused

- **WHEN** the list is empty, or a tool has no outline
- **THEN** the response is 409

### Requirement: A finger hole is cut at its resolved depth

A finger hole MUST cut at its own `depth_override`, else the placement's override, else the
bin's `cutout_depth`, clamped to `[5, wall_top_z − GF_BASE_HEIGHT − 2]`. Every shape MUST
produce a valid manifold and a watertight bin when cut.

#### Scenario: The depth falls back override → placement → bin

- **WHEN** a hole's depth is resolved with (override 12, placement 9), (none, 9), (none,
  none) at cutout depth 20, and with (1) and (99) against a 10 mm cap
- **THEN** the results are 12, 9, 20, 5 and 10 mm

#### Scenario: All seven shapes cut a valid manifold

- **WHEN** each of circle, cylinder, square, rectangle, filleted_rectangle, stadium and
  rounded_square is built with its defaults
- **THEN** every cutter is a non-empty `NoError` manifold

### Requirement: A stored finger hole rides on its tool into the bin

A tool MUST store its finger holes (its own frame); the tool→bin bridge MUST shift them with
the outline's centre shift, and the API MUST accept them on create and cut them into the bin.
`POST /api/tools/{id}/finger-holes` MUST replace the tool's holes with the posted list (an
empty list clears them; a missing tool is 404); each cut MUST be finite with a positive
radius, positive width/height when given, and a positive `depth_override` when given, else
409.

#### Scenario: A stored cylinder cuts the bin

- **WHEN** a tool with a radius-3 cylinder hole is asked for its bin
- **THEN** the bin is watertight and the hole removed the inscribed prism of its radius at
  the cutout depth (a radius-3 drill: 563.04 mm³ at the 0.01 mm sagitta tolerance)

#### Scenario: A hole set after creation cuts the bin

- **WHEN** a stored tool with no holes is given a radius-3 cylinder through
  `POST /api/tools/{id}/finger-holes`
- **THEN** the tool now lists the hole and its bin is smaller by the same inscribed prism

#### Scenario: A bad hole is refused and an empty list clears

- **WHEN** the list holds a hole with radius 0 or a NaN coordinate
- **THEN** the answer is 409; with `[]` the tool's holes are empty and the answer is 200

#### Scenario: A hole with a non-positive depth is refused

- **WHEN** the list holds a hole with `depth_override` 0, negative or non-finite
- **THEN** the answer is 409 and the tool's holes are unchanged

#### Scenario: A hole's depth override round-trips and cuts at that depth

- **WHEN** a hole is stored with `depth_override` 10 on a tool whose pocket is 20 mm deep
- **THEN** the tool lists the override, and the bin's hole is cut at 10 mm (the removed
  volume is smaller than the same hole with no override), still watertight

### Requirement: A pocket and its finger holes are bevelled at the top face

A bin with `cutout_chamfer > 0` MUST cut a tapered bevel around every pocket and every finger
hole, from the top face down to the feature's own outline, of the same width all the way
round: the feature's cross-section offset outward by the bevel width at the top face, tapering
to the outline at the bevel's floor. The width MUST be clamped to `pocket_depth - 1` per
feature.

#### Scenario: A bevel is a bounded wedge that grows with the width

- **WHEN** a 42 × 24 pocket in a 2×1×4 bin (magnets off, lip off, cutout depth 20) is cut
  with chamfer 0.5, 1.0, 2.0 and 4.0 mm
- **THEN** each bevel grows with the width, stays under the wedge bound around the pocket's
  perimeter, and the bin stays watertight

#### Scenario: A bevel cannot punch through a shallow pocket

- **WHEN** a 1.6 mm pocket is asked for a 2 mm chamfer, or a 20 mm pocket for a 30 mm one
- **THEN** the bevel is cut at 0.6 mm, and the 30 mm request is identical to 19 mm

#### Scenario: A bevel is the same width all the way round an outline

- **WHEN** an L-shaped outline (a 60 × 10 arm on a 20 × 20 leg) is bevelled at 2 mm
- **THEN** the bevel's top opening is the outline offset by 2 mm (1120 mm2, not the 1024 mm2 an
  affine scale gives) and its floor is the outline itself (800 mm2)

### Requirement: A finger-hole bevel sits on the hole's own outline

A finger hole's bevel MUST be the frustum of its outline: the plan outline for the flat
shapes, the **dish rim** radius for a ball dish, the hole radius for a drill.

#### Scenario: A drill and a ball dish are bevelled on their own outlines

- **WHEN** a radius-3 drill and a radius-6 ball dish are bevelled at 0.8 mm
- **THEN** each removes a bevel wider at the top than the hole, and the bin stays watertight

#### Scenario: No pockets, no bevel

- **WHEN** a bin with no pockets is built with a 2 mm chamfer
- **THEN** its volume equals the unchamfered shell

### Requirement: A finger channel is a bin-level scoop clipped to the interior

A `BinSpec` MAY carry `channels` (bin-space millimetres). Each channel MUST be cut with the
same seven cutters as a finger hole, whether or not the bin holds tools, and MUST be clipped
to the bin interior prism so it never breaches the wall.

#### Scenario: A channel cuts an empty bin

- **WHEN** a 2×1×4 bin (magnets off, lip off, cutout depth 20) carries a radius-5 drill
  channel at its centre
- **THEN** the channel removes the inscribed prism of a radius-5 circle at 20 mm and the bin
  is watertight

#### Scenario: A channel in the wall margin is clipped

- **WHEN** the same drill sits at x = 2 (inside the wall keep-out)
- **THEN** the cut stops at the interior, so it removes less than the centred channel, and the
  bin is watertight

#### Scenario: Every channel shape cuts a valid bin

- **WHEN** a stadium 24 × 10, a rectangle 12 × 8 and a ball dish r6 are cut as channels
- **THEN** each bin is `NoError` and watertight

### Requirement: A channel's top edge is bevelled and clipped

A channel MUST be bevelled by `cutout_chamfer` like a finger hole and its bevel MUST be
clipped to the interior.

#### Scenario: A bevelled channel is clipped as well

- **WHEN** a radius-5 drill channel is cut with a 0.8 mm chamfer
- **THEN** the bin is smaller than the unbevelled channel and watertight

### Requirement: A channel's centre is clamped into the wall keep-out

A channel's footprint MUST be its radius for a circle or a drill, and the rotated box of its
width × height for the rectangular family (2 × radius when unset). Its centre MUST be
clamped into `[margin + half, extent − margin − half]` where `margin` is
`inset + clearance + padding`; a channel larger than the keep-out MUST be centred.

#### Scenario: A dragged channel is pulled back

- **WHEN** a 5 mm half-extent channel is clamped in a 2×1 bin with margin 2.6
- **THEN** the x bounds are 7.6 and 76.4, a centre of 2 snaps to 7.6, and a channel larger
  than the keep-out centres at 42

### Requirement: One cut vocabulary and one outline primitive

Every finger hole and every bin-level channel MUST be the same type (`sporvaerk_core::Cut`
with `CutShape`), and every plan outline MUST be one rounded rectangle: a circle, square,
stadium and rounded square are that vehicle with different footprints and corner radii.

#### Scenario: The outline family is one rounded rectangle

- **WHEN** a square, a rectangle, a stadium and a rounded square are asked for their plan
  outline
- **THEN** each answers with width, height and corner radius (square 0, stadium half the
  short side, rounded square 20 % of the short side clamped to half); a circle and a drill
  answer with none

#### Scenario: One shape classification

- **WHEN** the workspace is searched for a shape enum
- **THEN** there is one (`CutShape` in `sporvaerk-core`); the geometry, store and API
  consume it

### Requirement: Curves are tessellated to a tolerance, not a segment count

A curve MUST be approximated so every chord's sagitta is at most `CURVE_TOLERANCE_MM`
(0.01 mm), with a segment count `n = pi / acos(1 − tol / r)` clamped to `[8, 256]`; no fixed
segment count may be used.

#### Scenario: The chord error holds the tolerance for every radius

- **WHEN** a drill removes the inscribed prism of its radius
- **THEN** the sagitta of the emitted arc is ≤ 0.01 mm for r 0.5..25, the segment count rises
  with the radius, and a tiny radius stays at 8 and a huge one at 256

### Requirement: A cut removes the volume of its own outline

A cut MUST remove exactly the volume of its own outline at the resolved depth — its own
prism for a rectangle or square, its own rounded-rectangle area for the outline family, its
sphere cap within 1 % for a ball dish, its filleted profile for the filleted rectangle. No
cutter carries an overshoot: its top is coplanar with the bin's top and the difference is
exact.

#### Scenario: A flat pocket removes exactly its prism

- **WHEN** a 40 × 20 pocket is cut at 20 mm in a 2×1×4 bin
- **THEN** the bin is smaller by 16000.000000 mm³ (1e-6) and watertight

#### Scenario: A bevelled edge is a bounded wedge

- **WHEN** a 42 × 24 pocket is bevelled at 0.5..4 mm
- **THEN** the bevel grows with the width, stays under the wedge bound around the perimeter,
  and every bevel is clamped to `pocket_depth − 1`

### Requirement: A traced outline can be enforced mirror-symmetric

`sporvaerk-core::symmetry` MUST fit a mirror axis to a closed ring — the ring's principal
axis, refined by a search over angle and offset that maximises the ring's self-mirror IoU —
split the ring at the axis, resample both halves by arc length, average them, and mirror
the averaged half into a closed symmetric ring. The result MUST be symmetric to within
1e-6 in the axis frame.

#### Scenario: A symmetric rectangle is already its own mirror

- **WHEN** a 40 × 20 rectangle is enforced symmetric
- **THEN** the result equals the rectangle (within 0.01 mm) and the score is 1.0

#### Scenario: An asymmetric ring becomes symmetric and keeps its area

- **WHEN** a ring with one side pushed out by 2 mm is enforced symmetric
- **THEN** every point's mirror is within 1e-6 of a point on the ring, and the area changes
  by less than 1 %

#### Scenario: The axis is recovered from a tilted, offset ring

- **WHEN** a symmetric ring is rotated by 20° and shifted 3 mm
- **THEN** the fitted axis angle is within 0.5° of 20° and its offset is within 0.5 mm

### Requirement: The symmetry rule refuses a ring it cannot split

A ring that does not cross the axis exactly twice MUST be refused as `NoAxis`; a ring of
fewer than 8 points MUST be refused. A refusal MUST never fall back to the un-symmetrised
ring.

#### Scenario: A ring the axis cannot split is refused

- **WHEN** a ring whose shape does not cross any candidate axis twice is enforced symmetric
- **THEN** the rule answers `NoAxis`

### Requirement: Symmetry is a trace option applied before smoothing

`trace_mask` and `trace_corrected_mask` MUST take a `symmetrize` flag. When it is true the
mask ring is converted to millimetres and enforced symmetric BEFORE the smoothing pass; the
smoothing then runs on the symmetric ring. When it is false the trace is unchanged. A trace
whose ring cannot be enforced MUST be refused, never silently un-symmetrised.

#### Scenario: A symmetric trace stays symmetric after smoothing

- **WHEN** an asymmetric mask is traced at level 0.5 with `symmetrize: true`
- **THEN** the returned outline is mirror-symmetric (self-mirror IoU ≥ 0.999) and its
  bounding box is within 1 mm of the unsymmetrised trace's

#### Scenario: Without the flag nothing changes

- **WHEN** the same mask is traced with `symmetrize: false`
- **THEN** the outline is the r22 outline, and the answer carries `symmetrize: false` and no
  symmetry info

### Requirement: A placed layout is built from centres the caller names

`placed_pocket` MUST build a tool's pocket at a caller-named centre and rotation: the outline
is smoothed as its row asks, grown by the fit clearance, rotated about its own bounding centre
by any angle, and translated so the grown pocket's bounding-box centre lands on `(x, y)` in the
bin's layout frame (millimetres from the bin's top-left, y down). The wall inset and the grid
stay the auto-size rule's; the rule lives in `sporvaerk-core`/`sporvaerk-geom`, never in the UI.

#### Scenario: A centred tool lands where it was told

- **WHEN** a 40 × 20 outline with clearance 1 is placed at (42, 21) rotation 0
- **THEN** its grown pocket's bounding-box centre is (42, 21) and the pocket spans 52 × 32 mm

#### Scenario: A quarter turn swaps the extents

- **WHEN** the same outline is placed at rotation 90
- **THEN** the pocket's bounding box is 32 × 52 mm and its centre is still the placed centre

#### Scenario: A free angle turns the pocket

- **WHEN** the same outline is placed at rotation 30
- **THEN** the pocket's bounding box is wider and taller than at rotation 0 and its centre is
  still the placed centre

### Requirement: The API builds a bin from a placed layout

`POST /api/bins/layout` MUST accept the bin options and placements `{ tool_id, x_mm, y_mm,
rotation_deg }`, build each pocket at its placement and return the STL with `x-sporvaerk-grid`,
`-rotations`, `-volume-mm3`, `-triangles`, `-watertight`, `-placements`. With no grid named the
grid is `auto_size` over the pockets and the group is centred in it; a named `grid_x`/`grid_y`
is kept as sent. A rotation is any finite angle, normalised into [0, 360); an outline-free
tool or an unfit grid is 409.

#### Scenario: One placed tool becomes a bin

- **WHEN** a stored 40 × 20 tool is placed at (42, 21) in a 2 × 1 grid
- **THEN** the answer is `model/stl`, grid `2x1`, rotations `id:0`, watertight, with the
  volume and triangle count in the headers

#### Scenario: A bad placement is refused

- **WHEN** the tool has no outline, or the grid is 0, or the grid is unfit
- **THEN** the answer is 409 and no STL is returned

#### Scenario: Two placed tools fit a grid with no grid named

- **WHEN** two stored 40 × 20 tools are placed 44 mm apart with no `grid_x` or `grid_y`
- **THEN** the answer is `model/stl`, grid `3x1`, rotations `a:0,b:0`, watertight, and the
  group is centred in the grid

#### Scenario: A named grid overrides the fit

- **WHEN** the same two placements are sent with `grid_x: 4, grid_y: 1`
- **THEN** the answer is grid `4x1` and the placements are not shifted

#### Scenario: A fit grid too large is refused

- **WHEN** the placed pockets span more than the largest grid the generator accepts
- **THEN** the answer is 409

#### Scenario: Half a grid is refused

- **WHEN** only `grid_x` is sent without `grid_y`
- **THEN** the answer is 409

#### Scenario: A free angle builds a watertight bin

- **WHEN** a stored 40 × 20 tool is placed at rotation 30 in a named grid
- **THEN** the answer is `model/stl`, watertight, and `x-sporvaerk-rotations` carries the angle 30

### Requirement: A placed layout answer names where every pocket landed

Every `POST /api/bins/layout` answer MUST carry
`x-sporvaerk-placements: id:x_mm:y_mm:rot,…` in input order: the placements after any fit
centring, unchanged when the caller named the grid.

#### Scenario: The answered placements are the ones the pockets were cut at

- **WHEN** a fit centred a group whose centre was 1 mm right of the grid's centre
- **THEN** `x-sporvaerk-placements` carries each tool's id, its centre shifted by −1 mm in x
  and its quarter turn

#### Scenario: A named grid leaves the placements alone

- **WHEN** a placed layout is sent with an explicit grid
- **THEN** `x-sporvaerk-placements` repeats the caller's centres and turns

### Requirement: A bin answer reports the inset its cut kept

Every bin answer (`POST /api/bins/layout`, `/api/bins/nest` and `POST /api/tools/{id}/bin`) MUST
carry `x-sporvaerk-inset-mm`: the inset the pockets were clipped to, in millimetres, as
`interior_inset` computed it — the wall/lip rule (`2.6` with the stacking lip, `1.6` without)
or the request's `margin_mm` when that is larger. The number MUST be the one the answer's own
cut used, never a constant.

#### Scenario: A bin with the stacking lip reports the lip's reach

- **WHEN** a bin is built with the stacking lip on (the default) and `margin_mm: 0`
- **THEN** the answer carries `x-sporvaerk-inset-mm` `2.6000`

#### Scenario: A bin without the stacking lip reports the wall thickness

- **WHEN** the same bin is built with `stacking_lip: false` and `margin_mm: 0`
- **THEN** the answer carries `x-sporvaerk-inset-mm` `1.6000`

#### Scenario: Both bin routes report the same inset

- **WHEN** a single-tool bin and a placed layout are built with the same lip and margin
- **THEN** both answers carry the same `x-sporvaerk-inset-mm`

#### Scenario: A bin with no margin named reports the default 5 mm

- **WHEN** a bin is built without `margin_mm`
- **THEN** the answer carries `x-sporvaerk-inset-mm` `5.0000`, with or without the lip

### Requirement: Disjoint parts are composed, not unioned

The geometry engine MUST combine pairwise-disjoint parts with `Manifold::compose` rather than a
CSG union: the magnet-hole cylinders, the base units of the shell, and any cutter batch whose
parts do not touch. Parts that overlap (the wall onto the base deck, a bevel against its
pocket) MUST still go through a boolean. Composing MUST NOT change the result: the bin's
volume, triangle count and watertightness MUST match the unioned build for the same spec.

#### Scenario: A bin with magnets composes the hole cylinders

- **WHEN** a 3×5×4 bin is built with magnets and the stacking lip
- **THEN** the mesh is watertight, the status is `NoError`, and the volume and triangle count
  equal the unioned build's (713336.5848 mm³ and 17004 triangles for the default spec)

#### Scenario: Composed holes still cut

- **WHEN** the composed magnet cutter is subtracted from the composed shell
- **THEN** every hole is present (the volume is the shell less 60 holes) and the mesh is
  watertight

#### Scenario: Overlapping parts still take the boolean

- **WHEN** the wall is added to the composed base deck
- **THEN** the union is a boolean (the wall overlaps the units) and the shell's triangle count
  and volume equal the `batch_boolean(Add)` shell's

### Requirement: A stored bin keeps its channels

A stored bin MUST keep its bin-level channels (`channels` on the stored row): creating or
replacing a bin with a channel stores it, and reading the bin back returns the same cuts.
`POST /api/bins/layout` and `POST /api/bins/nest` MUST refuse a channel whose
`depth_override` is non-positive or non-finite with 409.

#### Scenario: A channel round-trips through the store

- **WHEN** a bin is created with one channel and read back
- **THEN** the stored bin lists the same channel; replacing it with two and reading back
  returns two

#### Scenario: A channel on the wall edge is clamped inside

- **WHEN** a bin is posted with a channel centred on the bin's wall edge
- **THEN** the answer's cut is the clamped channel (the bin stays watertight), not a hole
  through the wall

#### Scenario: A channel with a non-positive depth is refused

- **WHEN** a channel is posted with `depth_override` 0 or negative
- **THEN** the answer is 409 and no bin is built

### Requirement: A grid is a whole number of cells

`sporvaerk-core` MUST accept only a grid of whole cells: `grid_fits` is false when `grid_x` or
`grid_y` is below 1 or is not an integer. Every bin route (`/api/bins/generate`,
`/api/bins/layout`, `/api/bins/nest`, `/api/tools/{id}/bin`, stored bins) MUST refuse a
fractional `grid_x`/`grid_y` with 409 naming whole cells. The deck builder MUST build whole
equal cells only.

#### Scenario: A fractional grid is refused

- **WHEN** `grid_fits(2.5, 1.0)` is asked, or a bin is posted with `grid_x: 2.5`
- **THEN** `grid_fits` is false and the answer is 409 naming whole cells

#### Scenario: A whole-cell grid is still accepted

- **WHEN** a stored 40 × 20 tool is auto-sized or a 2×2 bin is posted
- **THEN** the grid is whole cells and the bin is built

### Requirement: A bin answer reports the pocket depth ceiling

Every bin answer (`POST /api/bins/layout`, `POST /api/bins/nest`, `POST /api/bins/generate`
and `POST /api/tools/{id}/bin`) MUST carry `x-sporvaerk-max-depth-mm`: the deepest pocket the
answer's `height_units` allows — `height_units × 7 − 4.75 − 2` mm, the number `build_bin`
clamps every pocket and cut depth to — as four decimals.

#### Scenario: A four-unit bin allows a 21.25 mm pocket

- **WHEN** a bin is built with `height_units` 4
- **THEN** the answer carries `x-sporvaerk-max-depth-mm` `21.2500`

#### Scenario: A two-unit bin allows a 7.25 mm pocket

- **WHEN** the same bin is built with `height_units` 2
- **THEN** the answer carries `x-sporvaerk-max-depth-mm` `7.2500`

### Requirement: The layout routes keep the requested padding

`POST /api/bins/layout` and `POST /api/tools/{id}/bin` MUST accept `padding` (mm, default 0):
a fit adds `2 × padding` to the span `auto_size` sizes the grid from, and the layout route
clamps every channel centre into the keep-out `inset + clearance + padding`. A named grid
MUST honour its placements as sent. A negative or non-finite padding MUST answer 409.

#### Scenario: Padding grows the fitted grid

- **WHEN** a 70 × 20 tool is fitted with padding 0 and with padding 5
- **THEN** the answer's `x-sporvaerk-grid` is `2x1` and `3x1`

#### Scenario: A channel keeps the padding from the wall

- **WHEN** a channel is sent at the wall edge with padding 0 and with padding 5
- **THEN** the second channel is clamped to the wider keep-out and the two volumes differ

#### Scenario: A negative padding is refused

- **WHEN** `/api/bins/layout` or `/api/bins/nest` is posted with `padding: -1`
- **THEN** the answer is 409

### Requirement: A bin's outer margin is the keep-out every cut respects

`BinSpec.margin_mm` MUST raise the interior inset to
`max(bin_interior_inset(wall_thickness, stacking_lip), margin_mm)`, and the pocket clip, the
channel clip, the finger-hole clip and every chamfer MUST use that inset, so nothing is cut
closer to the bin's edge than the margin. `BinSpec`'s own default is 0 (the wall/lip rule
alone); the bin routes default to `DEFAULT_MARGIN_MM`.

#### Scenario: A pocket past the margin is clipped

- **WHEN** a pocket that spans a 2 × 1 bin is cut with `margin_mm: 5` and with `margin_mm: 0`
- **THEN** both bins are watertight and the 5 mm bin has the larger volume (less cut at the wall)

#### Scenario: A margin below the wall rule keeps the rule

- **WHEN** the interior inset is asked for a 1.6 mm wall, the lip on and a margin of 1 mm
- **THEN** the inset is 2.6 mm

### Requirement: A bin answer reports the interior rect its cut kept

Every bin answer MUST carry `x-sporvaerk-interior-mm: minX:minY:maxX:maxY` in the layout frame
(millimetres from the bin's top-left, y down): `interior_layout_rect`, the wall/lip inset plus
0.25 mm in from each layout edge (the layout frame sits 0.25 mm outside the solid, which is
0.5 mm smaller than the grid). The layout route MUST pull placements to that same rect, and
the header MUST be the rect the answer's cut used.

#### Scenario: A 2 x 1 bin at margin 5 reports its interior

- **WHEN** a 2 x 1 bin is built with the lip off and `margin_mm: 5`
- **THEN** the answer carries `x-sporvaerk-interior-mm` `5.2500:5.2500:78.7500:36.7500`

#### Scenario: A pocket spanning the bin is cut to the clipped area

- **WHEN** a 76 x 30 pocket is cut 20 mm deep in that bin
- **THEN** the bin loses 73.5 x 30 x 20 mm3 — the pocket clipped to the reported interior

#### Scenario: A pocket inside the interior is cut whole

- **WHEN** a 40 x 20 tool with clearance 1 is placed inside the reported interior
- **THEN** the bin loses the whole 42 x 22 x 20 mm3 pocket

### Requirement: A layout answer can report the rings it cut

`POST /api/bins/layout?rings=1` (or `rings=true`) MUST answer JSON instead of the STL: the
grid, the interior rect, the resolved placements, one ring per placement — the pocket
cross-section grown by the fit clearance and clipped to the interior, in the layout frame —
and the clamped channels. `pocket_rings` MUST be the same cross-section `pocket_cutter`
extrudes.

#### Scenario: A thin neck is reported grown by its clearance

- **WHEN** a 7 mm wide outline is placed with clearance 5
- **THEN** the reported ring is 17 mm wide and the bin loses 17 x 30 x 20 mm3

#### Scenario: A ring taller than the interior is reported clipped

- **WHEN** a 40 x 60 outline with clearance 1 sits in a 2 x 1 bin at margin 5
- **THEN** the reported ring is 31.5 mm high with its top at 5.25

#### Scenario: The ring is the pocket the cut makes

- **WHEN** a 40 x 20 outline with clearance 5 is placed in a 2 x 1 bin
- **THEN** the ring is 50 x 30, centred on the placement, and the bin loses its area x depth

### Requirement: The tool margin keeps every pocket clear of the others and the wall

Every placed pocket MUST keep its margin footprint — the pocket grown by half the `padding` —
inside the bin interior and clear of every other pocket's footprint: the gap between two
pockets MUST be at least the padding (two tools share the band, so it is the padding and not
twice it), and padding 0 still forbids overlapping pockets. `tool_margin_shifts` MUST answer
the shifts that settle it, or None when they cannot be settled.

#### Scenario: Two pockets closer than the margin are pushed to the margin

- **WHEN** two 40 x 20 pockets sit 10 mm apart at padding 5
- **THEN** the second is shifted so the gap is 5 mm and the first does not move

#### Scenario: Two pockets that keep the margin are left alone

- **WHEN** two 40 x 20 pockets sit 5 mm apart at padding 5
- **THEN** every shift is zero

#### Scenario: A footprint through the wall keep-out is pulled inside

- **WHEN** a 40 x 20 pocket at y 12 in the interior 5..79 x 5..37 is given padding 5
- **THEN** its footprint's top is pulled to y 5, so the pocket's top is at y 7.5

#### Scenario: Three pockets all keep the margin

- **WHEN** three overlapping pockets are settled at padding 5 in a 195 x 195 interior
- **THEN** every pair's gap is at least 5 mm

### Requirement: A channel pinned to a tool rides that tool's move

A `Cut` MUST carry an optional `pinned_to` tool id. A channel pinned to a placed tool MUST be
carried by that tool's move: its centre turns about the tool's placement centre by the
rotation delta and shifts by the translation, and its own rotation adds the delta. The tool
MUST never be moved by its channel; a channel pinned to a tool that is not on the board MUST
be freed (its pin cleared).

#### Scenario: A pinned channel shifts with its tool

- **WHEN** a tool moves 8 mm right and 10 mm down and a channel is pinned 74 mm below it
- **THEN** the channel's centre moves by the same 8 and 10 mm and its rotation is unchanged

#### Scenario: A pinned channel turns with its tool

- **WHEN** the tool turns a quarter turn clockwise and the channel sits 74 mm below it
- **THEN** the channel sits 74 mm to the left of the tool's centre and its own rotation rises by 90

#### Scenario: The channel never moves the tool

- **WHEN** the pinned channel is moved or turned
- **THEN** the tool's placement is unchanged

### Requirement: A bin label is text raised on or engraved into the top face

`BinSpec.labels` MUST carry text labels: text, anchor (`x_mm`, `y_mm`), `rotation_deg`, `size_mm`, `depth_mm`, `family` (the bundled DejaVu Sans or Serif Bold) and `mode`. Glyphs MUST be outlined, flattened, wound with counters as holes, centred, turned and extruded by `depth_mm`: `raised` unions on the surface, `engraved` cuts it. Inside the interior rect the surface is the top of what the cuts leave under the anchor; outside it, the lip top or wall top. Empty text adds nothing.

#### Scenario: A label lays out as rings with an area

- **WHEN** a label of "AB" at 1.4 mm is laid out
- **THEN** its rings cover 1.2128 mm² for both the sans and the serif face

#### Scenario: An engraved label removes its area times its depth

- **WHEN** a 1.4 mm "AB" label at depth 1 mm is engraved into a 1 x 1 bin
- **THEN** the bin loses its text area times 1 mm of volume

#### Scenario: A raised label adds its area times its depth

- **WHEN** the same label is raised instead
- **THEN** the bin gains its text area times 1 mm of volume

#### Scenario: A lipped bin raises its label from the lip top

- **WHEN** a raised label sits on the rim of a bin with a stacking lip
- **THEN** it stands on the lip top, 4.4 mm above the wall top

#### Scenario: A label inside the interior sits on what is under it

- **WHEN** a label's anchor is inside the interior rect
- **THEN** it stands on the wall top over solid material, and on the floor over a pocket

#### Scenario: An empty label adds nothing

- **WHEN** a label's text is blank or its depth is 0
- **THEN** the bin's volume is unchanged

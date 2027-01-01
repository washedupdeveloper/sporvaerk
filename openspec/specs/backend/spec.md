# backend Specification

## Purpose
The Rust backend of sporvaerk: a three-crate cargo workspace (pure rules, SQLite
persistence, HTTP surface plus the `sporvaerk` binary) built with crane as split dependency
artefacts, with a gate that runs the shipped binary and a dev shell cached by nix-direnv.

## Requirements

### Requirement: The backend is a Rust workspace

The backend MUST be a cargo workspace under `backend/` with three crates: `sporvaerk-core`
for domain types and pure rules, `sporvaerk-store` for persistence, `sporvaerk-api` for the
HTTP surface and the `sporvaerk` binary. `sporvaerk-core` MUST NOT depend on a database, a
web framework or the filesystem.

#### Scenario: The binary builds from the workspace

- **WHEN** `nix build .#backend` runs
- **THEN** the build produces `bin/sporvaerk` and its build inputs contain no system sqlite

#### Scenario: The core crate is pure

- **WHEN** `backend/crates/core/Cargo.toml` is read
- **THEN** its only dependencies are `serde` and `thiserror`

### Requirement: The pocket depth rule has one implementation

`sporvaerk-core` MUST implement `depth_at(t, t_max) = (t_max + min(t, t_max)) / 2`,
`quantise_depth_up(value, step)`, the 5 mm floor with the bin maximum clamp, and the
override -> thickness -> cutout-depth precedence. Every other crate MUST call these.

#### Scenario: Handle thick, bit holder thin

- **WHEN** the rule is asked for the depth of a 33 mm handle and a 13 mm bit holder
- **THEN** the depths are 33.0 mm and 23.0 mm, and at step 2.0 mm they are 34.0 and 24.0

#### Scenario: A flat rule fails the tests

- **WHEN** `depth_at` is replaced by a constant `t_max`
- **THEN** `cargo test` fails

### Requirement: Storage is SQLite with versioned migrations

`sporvaerk-store` MUST persist tools and their thickness stations in SQLite, with the schema
owned by an ordered migration list tracked in `PRAGMA user_version`. Opening a store twice
MUST apply nothing the second time, a missing tool MUST be a typed `NotFound` error, and
deleting a tool MUST delete its stations. A trashed tool MUST leave `list_tools` and keep its
row, addressable by `get_tool`.

#### Scenario: A tool round trips

- **WHEN** a tool is created with a name and thickness and read back from a reopened file
- **THEN** the name, thickness and version are the ones written

#### Scenario: Stations are replaced, not appended

- **WHEN** a tool's stations are replaced twice
- **THEN** only the second set is stored, in order

#### Scenario: A missing tool is not a sqlite error

- **WHEN** a tool id that does not exist is read
- **THEN** the result is `StoreError::NotFound(id)`

#### Scenario: A trashed tool waits in the trash until restored

- **WHEN** a tool is trashed, listed and restored
- **THEN** it leaves `list_tools`, appears in `list_trashed`, `get_tool` still reads it, and
  restoring puts it back in `list_tools`

#### Scenario: Trashing keeps a stored bin, purging prunes it

- **WHEN** a tool with a stored bin is trashed and then purged by `empty_trash`
- **THEN** the bin still holds its placement after the trash, and is gone after the purge

### Requirement: The HTTP surface is a testable router

`sporvaerk-api` MUST expose `/health`, `GET|POST /api/tools`, `GET|DELETE /api/tools/{id}`,
`POST /api/tools/{id}/name`, `POST /api/tools/{id}/thickness-profile`, the trash routes
`POST /api/tools/{id}/trash`, `POST /api/tools/{id}/restore`, `GET /api/tools?trash=1` and
`POST /api/tools/trash/empty`, with one error type mapped to HTTP statuses. The router MUST
be constructible as a value so tests drive it without binding a socket.

#### Scenario: A tool's whole lifecycle over HTTP

- **WHEN** a tool is created, listed, read and deleted against the in-memory router
- **THEN** the statuses are 201, 200 with one entry, 200 with the tool, 204, and then 404

#### Scenario: The profile response carries the depths

- **WHEN** a profile of a 33 mm and a 13 mm station is posted with step 2.0
- **THEN** the response reports `t_max` 33.0 and depths `[34.0, 24.0]`

#### Scenario: An empty name is refused

- **WHEN** a tool is created with a blank name
- **THEN** the status is 409 and the body names the field

### Requirement: The flake builds Rust with split dependency artefacts

The flake MUST build the workspace with crane as two derivations: `cargoArtifacts`
(`buildDepsOnly`, from a fileset of `Cargo.toml`, `Cargo.lock` and `crates/`) and the
package built on top of it. An edit to our crates MUST leave the `cargoArtifacts`
derivation path unchanged; a dependency change MUST change it.

#### Scenario: A source edit does not rebuild dependencies

- **WHEN** a line is edited in `backend/crates/core/src/lib.rs`
- **THEN** `cargoArtifacts.drvPath` is the same store path as before the edit

#### Scenario: A dependency edit does move the artefacts

- **WHEN** a feature is added to a workspace dependency in `backend/Cargo.toml`
- **THEN** `cargoArtifacts.drvPath` is a different store path

### Requirement: The gate proves the shipped binary, not just the build

`checks.backend-smoke` MUST run the packaged `sporvaerk` binary over a real SQLite file:
answer `/health`, create a tool, post a thickness profile, read the depths back, read the
tool back, delete it and see 404 afterwards.

#### Scenario: The smoke check passes on the packaged binary

- **WHEN** `nix build .#checks.x86_64-linux.backend-smoke` runs
- **THEN** it prints a PASS line naming health, create, profile, read-back, delete and 404

### Requirement: The dev shell is cached by nix-direnv

The flake MUST expose a default dev shell carrying rustc, cargo, clippy, rustfmt,
cargo-nextest and openspec from its own pin, with `.envrc` containing `use flake`, and the
shell hook MUST write its banner to stderr only. Because nix-direnv evals the hook in the
shell that entered the directory, the hook MUST be shell-agnostic: one line, one store path,
optionally followed by `|| true`, with no command substitution, braced group, list, pipe or
redirection.

#### Scenario: Entering the directory reuses the cached shell

- **WHEN** `direnv exec . rustc --version` runs after the shell has been cached
- **THEN** a `.direnv/flake-profile-*` exists and the call returns without re-evaluating

#### Scenario: The hook does not corrupt stdout

- **WHEN** `nix develop -c jq -n '{ok:true}' 2>/dev/null` runs
- **THEN** stdout is valid JSON

#### Scenario: Fish sources the hook without a syntax error

- **WHEN** `direnv export fish` is sourced by fish
- **THEN** fish prints the banner to stderr, reports no syntax error, and the exported
  environment still provides `cargo` and `CARGO_TARGET_DIR`

#### Scenario: A bash-only hook fails the gate

- **WHEN** `shellHook` is a braced group or command substitution instead of one command word
- **THEN** `checks.devshell-hook` fails and names the offending hook text

### Requirement: A pin check fails on toolchain drift

`checks.pins` MUST record the resolved `rustc` and `openspec` versions and fail when they
differ from the recorded literals, and MUST prove the comparer can fail.

#### Scenario: The pin check reports and self-tests

- **WHEN** `nix build .#checks.x86_64-linux.pins` runs
- **THEN** its output has one `tool version` line per pinned tool and the build succeeds

### Requirement: A photo becomes an outline in millimetres

The tracing crate MUST decode a jpeg or png photo, find the sheet, scale it from the sheet's
known size (a perspective warp to a top-down 10 px/mm image) or from a two-point reference
length in millimetres, run the ONNX saliency model over the corrected photo, trace the mask's
borders, and return outlines in millimetres centred on each outline's bounding box, interior
holes kept. It MUST drop regions under the minimum area (150 mm², capped at 5000 px) and
smooth each ring at the caller's level.

#### Scenario: A sheet's four corners give the scale

- **WHEN** four corners on a 1000×1400 photo span a 500×700 px rectangle of a sheet declared
  A4
- **THEN** the corrected image is 2100×2970 px and mm per pixel is 0.1

#### Scenario: A reference length scales without a warp

- **WHEN** two reference points are 200 px apart and the typed length is 100 mm
- **THEN** mm per pixel is 0.5, the photo is not warped, and the sheet size is unknown

#### Scenario: A mask becomes a centred outline

- **WHEN** a 100×60 px mask rectangle is traced at 0.5 mm/px
- **THEN** one outline comes back 50 × 30 mm (within 2 mm), centred on its bounding box

#### Scenario: A dark tool on the sheet does not split the paper mask

- **WHEN** a 20×200 px dark tool lies on a bright sheet in the photo
- **THEN** the detected sheet still spans the whole sheet, not the larger half

### Requirement: Paper is neutral-bright, and the tool is not paper

Sheet detection MUST threshold on brightness AND saturation (paper is bright and close to
grey; a coloured surface under it is not), MUST close small gaps and fill enclosed holes, and
MUST return corners ordered top-left, top-right, bottom-right, bottom-left.

#### Scenario: A wooden surface is not a sheet

- **WHEN** a bright sheet lies on a saturated warm brown surface
- **THEN** the detected quad is the sheet's bounds, not the frame's

#### Scenario: A dark frame has no sheet

- **WHEN** the photo is uniformly dark
- **THEN** detection returns no corners

### Requirement: The ONNX model runs in the Rust process

The model MUST run through `ort` against the system `onnxruntime`, lazily loaded once per
process, with `birefnet-general-lite` the default (its logits sigmoid-ed) and `isnet` the fast
option (probabilities as-is); input MUST be `[1,3,1024,1024]` normalised per channel and the
mask MUST come back at the photo's own size.

#### Scenario: The default model is the strongest local one

- **WHEN** a model choice is not given
- **THEN** it resolves to `birefnet-general-lite`

#### Scenario: Model names round-trip and unknown names are refused

- **WHEN** the model name is "isnet", "birefnet-lite", or "nope"
- **THEN** the first two resolve to their choices and the third resolves to none

### Requirement: A photo is uploaded and its sheet found

`sporvaerk-api` MUST accept a raw jpeg/png body on `POST /api/traces` and answer 201 with the
stored session plus the sheet's corners (TL, TR, BR, BL) and the suggested paper size. An
empty or undecodable body MUST be refused with 409, and the photo bytes MUST NOT appear in any
JSON answer.

#### Scenario: The upload finds the sheet

- **WHEN** a 300×400 photo of a 200×280 px bright neutral sheet on a saturated background is
  posted to `/api/traces`
- **THEN** the answer is 201, the corners span the sheet, the suggested paper is a4, and the
  photo bytes are not in the JSON

#### Scenario: The sheet scale is the paper's

- **WHEN** the four corners are posted to `/sheet` with paper a4
- **THEN** the trace reports mode sheet, paper a4 and mm/px 0.1 on the 10 px/mm corrected photo

#### Scenario: The caliper scale warrants its own length

- **WHEN** two points 200 px apart are posted to `/reference` with 50 mm
- **THEN** the trace reports mode reference, no sheet and mm/px 0.25

### Requirement: A trace is scaled by a sheet or by a caliper pair

The scale MUST be settable either by a sheet (`POST /api/traces/{id}/sheet`: four corners and
one of A4/Letter/A3/Tabloid, answering `mode: sheet` and mm/px) or by a reference pair
(`POST /api/traces/{id}/reference`: two points and a positive length, answering `mode:
reference` and `length_mm / |end − start|`). An unknown paper, a pair closer than 5 px or a
non-positive length MUST be refused with 409. An unscaled trace MUST answer 409 on `/trace`; a
missing models directory MUST answer 503.

#### Scenario: The sheet is unknown

- **WHEN** the sheet route is given paper "b5"
- **THEN** the answer is 409

#### Scenario: The caliper pair is too short or zero

- **WHEN** the reference route is given two points 1.4 px apart, or a length of 0
- **THEN** both answers are 409

#### Scenario: No scale, no trace

- **WHEN** `/trace` is called before any scale is set
- **THEN** the answer is 409, not a 503

### Requirement: A mask ring is smoothed at a caller's level

The tracing crate MUST smooth each traced ring in millimetres with the pocket's own rule at a
level in 0..1 (default 0.5): Douglas-Peucker at `0.3 + level * 1.2` mm, Chaikin support points
2 mm in from each corner, three Chaikin iterations, and a 0.05 mm clean. A finer level keeps
more points; the smoothed ring MUST stay centred on its bounding box.

#### Scenario: The smoothing level sets how many corners the ring keeps

- **WHEN** a mask ring with sawtooth steps is traced at level 0 and at level 1
- **THEN** the level-1 outline has fewer points than the level-0 outline, and both stay centred

### Requirement: A scaled trace runs the model and stores an outline

`POST /api/traces/{id}/trace` MUST run the saliency model (default `birefnet-v2`,
`birefnet-v2-lite` optional, as specified under the model requirement), return the candidate
outlines in millimetres with their bounding boxes, store the largest outline on the session,
and `POST /api/traces/{id}/to-tool` MUST create a stored tool from it with smoothing off (the
outline is already the smoothed shape the user saw). `GET /api/traces/{id}/corrected` MUST
answer the corrected photo as a PNG.

#### Scenario: A stub mask becomes an outline and a tool

- **WHEN** the model paints a 100×60 px rectangle on a 2100×2970 corrected photo at 0.1 mm/px
- **THEN** `/trace` answers one outline about 10 × 6 mm, stores it on the session, and
  `/to-tool` creates a tool carrying the same point count

#### Scenario: The tool bin is watertight

- **WHEN** the stored tool's outline is used on `/api/tools/{id}/bin`
- **THEN** the bin is watertight and reports its grid, volume and triangle count

### Requirement: The binary ships its models and its runtime

The flake MUST ship the two model weights as fixed-output derivations and bake
`SPORVAERK_MODELS_DEFAULT` and `ORT_DYLIB_PATH` into the binary, with `SPORVAERK_MODELS` and
`ORT_DYLIB_PATH` still overridable at run time. The shipped binary's smoke check MUST upload
`tests/fixtures/a4-tool.jpg`, read its corners, set the sheet scale to 0.1 mm/px, trace with
`isnet` to an outline and store a watertight tool bin.

#### Scenario: The packaged binary traces without a wrapper

- **WHEN** the nix-built `sporvaerk` binary is started with no `ORT_DYLIB_PATH` or
  `SPORVAERK_MODELS` in its environment
- **THEN** it loads `libonnxruntime.so` from the baked path and finds the baked models
  directory

### Requirement: A traced outline reports its position in the sheet

`POST /api/traces/{id}/trace` MUST answer the corrected photo's size in millimetres (`photo_mm`)
and, for each outline, its bounding-box centre in corrected-photo millimetres from the sheet's
top-left (`origin_mm`), beside the outline's points, holes and size.

#### Scenario: The A4 corrected photo is 210 x 297 mm

- **WHEN** a trace is scaled by an A4 sheet and traced
- **THEN** `photo_mm` is [210, 297] within 0.01 mm

#### Scenario: A stub rectangle's origin is its centre

- **WHEN** the model paints a 100 x 60 px rectangle at (1000, 1400) on the 2100 x 2970
  corrected photo (0.1 mm/px)
- **THEN** the outline's `origin_mm` is [105, 143] within 0.6 mm and sits inside `photo_mm`

### Requirement: A trace's mask is served for the overlay

`POST /api/traces/{id}/trace` MUST answer a `mask_url` naming the traced mask, and
`GET /api/traces/{id}/mask` MUST return that mask as an RGBA PNG the corrected photo's size,
tinted with the UI accent and the mask value as alpha. The mask MUST be stored on the trace
session so a refresh does not re-run the model, and a mask request before a trace MUST be
refused with 409.

#### Scenario: The mask PNG is the corrected photo's size and the accent tint

- **WHEN** a scaled A4 trace is run with the stub masker
- **THEN** `GET /api/traces/{id}/mask` answers `image/png`, the PNG decodes to 2100 × 2970,
  and a masked pixel's RGBA is the accent colour with alpha 255 while an unmasked pixel is
  alpha 0

#### Scenario: A mask is refused before a trace

- **WHEN** `GET /api/traces/{id}/mask` is asked of a session that has not been traced
- **THEN** the status is 409

#### Scenario: The mask is stored with the session

- **WHEN** a trace has stored a mask and the session is read back
- **THEN** its `mask_png` is the bytes that were stored, and a missing session is not found

### Requirement: A trace releases its model memory between runs

`POST /api/traces/{id}/trace` MUST NOT retain the model's work buffers after the run: the
process's resident set MUST return to its pre-run level once the run finishes, so a second
trace with the same model on the same server does not exhaust memory.

#### Scenario: The second trace does not inherit the first trace's memory

- **WHEN** the same scaled trace is traced twice in a row on one server, with `isnet`
- **THEN** both answers are trace results, and the resident set after the second run is no
  larger than after the first

### Requirement: The trace models are BiRefNet V2

`POST /api/traces/{id}/trace` MUST accept `birefnet-v2` (the default when the body names no
model) and `birefnet-v2-lite`, and MUST refuse any other model name with 409. Both weights MUST
be packaged from the upstream BiRefNet V2 ONNX exports, fetched by sha256 and cross-checked by
md5, and both run with the same `[1, 3, 1024, 1024]` input at 10 px/mm.

#### Scenario: The default trace names the full V2 model

- **WHEN** a scaled trace is traced with no model in the body
- **THEN** the answer's `model` is `birefnet-v2`

#### Scenario: The lite V2 model is accepted

- **WHEN** a scaled trace is traced with `{"model":"birefnet-v2-lite"}`
- **THEN** the answer's `model` is `birefnet-v2-lite` and it carries at least one outline

#### Scenario: The removed models are refused

- **WHEN** a trace names `isnet` or `birefnet-general-lite`
- **THEN** the answer is 409

### Requirement: A trace's outline is re-smoothed from its stored mask

`POST /api/traces/{id}/smooth` MUST take a `level` in 0..1, re-derive the outlines from the
session's stored mask without running the model, store the largest outline with its level and
answer the `Traced` shape carrying that level. `POST /api/traces/{id}/trace` MUST accept an
optional `level` (default 0.5) and echo it back. A level outside 0..1, a session with no
stored mask, or a mask that traces to nothing MUST be refused with 409.

#### Scenario: A higher level re-smooths the stored mask without the model

- **WHEN** a traced session is smoothed at level 1.0
- **THEN** the answer's `level` is 1.0, its outline is the level-1.0 smoothing of the stored
  mask, and the session's stored outline is the new one

#### Scenario: The trace accepts a level and echoes it

- **WHEN** a trace is asked with `{"level": 0.25}`
- **THEN** the answer's `level` is 0.25 and its outline is the level-0.25 smoothing

#### Scenario: A level outside 0..1 is refused

- **WHEN** `/smooth` or `/trace` is given a level of 1.5 or −0.1
- **THEN** the status is 409

#### Scenario: A smooth before any trace is refused

- **WHEN** `/smooth` is asked of a session that has no stored mask
- **THEN** the status is 409

### Requirement: A trace may enforce symmetry

`POST /api/traces/{id}/trace` MUST accept an optional `symmetrize` boolean (default false).
When it is true the outline MUST be enforced mirror-symmetric before smoothing and the
answer MUST carry `symmetrize: true` and `symmetry { angle_deg, through: [x, y], score }`,
where `score` is the raw ring's self-mirror IoU in 0..1. The stored outline MUST be the
symmetric one. When the stored mask's ring cannot be split by an axis the answer MUST be
409 with a reason.

#### Scenario: A trace with symmetry on reports the fitted axis

- **WHEN** a scaled session is traced with `{"symmetrize": true}`
- **THEN** the answer's `symmetrize` is true, `symmetry.score` is between 0 and 1, and the
  outline's self-mirror IoU is at least 0.999

#### Scenario: A trace with symmetry off is unchanged

- **WHEN** a trace is asked with `{}` or `{"symmetrize": false}`
- **THEN** `symmetrize` is false, no `symmetry` object is returned, and the outline matches
  the r22 trace

### Requirement: Re-smoothing keeps the symmetry choice

`POST /api/traces/{id}/smooth` MUST accept an optional `symmetrize` boolean. When it is
absent the session's stored flag is used, so moving the smoothing slider keeps the symmetry
choice. The stored session MUST report the flag with the outline it holds.

#### Scenario: Re-smoothing keeps the stored symmetry flag

- **WHEN** a symmetric trace is re-smoothed with `{"level": 1.0}`
- **THEN** the answer is still symmetric, still reports `symmetry`, and the stored outline is
  the symmetric level-1.0 ring

#### Scenario: The stored session remembers the flag

- **WHEN** the session is read after a symmetric trace
- **THEN** it reports `symmetrize: true` with the outline it holds

### Requirement: A trace's outline can be replaced by hand

`POST /api/traces/{id}/outline` MUST accept `{ points: [{x, y}, …] }` in millimetres in the
trace's own frame and store it as the session's outline, leaving its level, model and symmetry
flag untouched. Fewer than three points or a non-finite coordinate MUST be refused with 409;
an unknown session MUST be 404. The stored ring MUST be what `POST /api/traces/{id}/to-tool`
turns into a tool.

#### Scenario: An edit is stored on the session

- **WHEN** a traced session's outline is posted back with one vertex moved
- **THEN** `GET /api/traces/{id}` answers the edited outline, the same level, model and
  symmetry flag, and `/to-tool` creates a tool whose outline is the edited ring

#### Scenario: Too few points is refused

- **WHEN** two points are posted to `/api/traces/{id}/outline`
- **THEN** the answer is 409 and the stored outline is unchanged

#### Scenario: An unknown session is not found

- **WHEN** an outline is posted to an id with no trace session
- **THEN** the answer is 404

### Requirement: The served mask is the model's mask

`POST /api/traces/{id}/trace` MUST trace the saliency mask the model returned, unmodified,
and `GET /api/traces/{id}/mask` MUST serve that same mask: no shadow trim, no hue test, no
region removal. The outline MUST be taken from that mask.

#### Scenario: A shadow-coloured fringe beside a tool stays in the mask

- **WHEN** the model's mask covers a tool and a band beside it whose colour matches a cast
  shadow
- **THEN** the served mask and the outline include that band, unchanged

#### Scenario: The served mask is the traced mask

- **WHEN** a trace has run and the mask is fetched
- **THEN** the mask's pixels are the model's mask pixels and the outline is taken from them

### Requirement: Paper corners are fitted to the sheet's edges under perspective

Sheet detection MUST return a quadrilateral whose four sides are fitted to the sheet's
actual edges (a perspective quad), not a minimum-area rectangle: the coarse quad comes from
the four sharpest turns of the mask's convex hull, each side is fitted to the outermost mask
pixels along its normal, and adjacent lines are intersected. When the fit fails or a fitted
corner moves more than 8 % of the frame diagonal from its coarse vertex, detection MUST fall
back to the minimum-area rectangle.

#### Scenario: A trapezoidal sheet gets its true corners

- **WHEN** a white sheet is photographed as a trapezoid (top edge shorter than the bottom)
- **THEN** each detected corner is within 4 px of the sheet's own corner

#### Scenario: A tool on the sheet does not pull an edge in

- **WHEN** a dark tool lies on the sheet near one edge
- **THEN** the fitted edge stays on the sheet's outer boundary, not the tool's outline

### Requirement: A bin is stored with its grid, options and placements

The store MUST persist a bin — name, grid, height units, magnets, stacking lip, cutout depth,
clearance, chamfer, and its placements in order (`tool_id, x_mm, y_mm, rotation_deg`) — in a
`bins` table added by a migration. `create_bin`, `get_bin`, `list_bins`, `replace_bin` and
`delete_bin` MUST round-trip it; a missing id MUST be `StoreError::NotFound(id)`.

#### Scenario: A bin round trips

- **WHEN** a bin with two placements is created, read back, replaced with one placement and
  listed
- **THEN** the placements come back in the order written, the replacement keeps the id, and a
  deleted bin is `NotFound`

#### Scenario: Listing filters by tool

- **WHEN** a bin holds tool b and `list_bins(Some(a))` is asked for a tool that left the board
- **THEN** the list is empty

### Requirement: Deleting a tool drops its placement from stored bins

Deleting a tool MUST remove that tool's placement from every stored bin. A bin left with no
placements MUST be deleted.

#### Scenario: A tool leaves a two-tool bin

- **WHEN** tool a is deleted and stored bins hold (a, b) and (a)
- **THEN** the first bin keeps b alone and the second bin is gone

### Requirement: Stored bins are routes on the HTTP surface

`sporvaerk-api` MUST expose `GET|POST /api/bins`, `GET|DELETE|PUT /api/bins/{id}`, with
`GET /api/bins?tool_id=N` filtering by a placed tool. A body MUST name a positive, fitting
grid, carry at least one placement and give each rotation as any finite angle, stored
normalised into [0, 360) — each refusal MUST be 409; an unknown bin id MUST be 404.

#### Scenario: A bin is stored, read, replaced and deleted

- **WHEN** a bin is posted, read, filtered by tool, replaced and deleted against the router
- **THEN** the statuses are 201, 200, one entry, 200 with the new grid, 204, and then 404

#### Scenario: A bad bin body is refused

- **WHEN** placements are empty, the grid is 0, or no grid is named
- **THEN** each is 409

#### Scenario: A stored bin keeps a free angle

- **WHEN** a bin is posted with a placement at rotation 30
- **THEN** the stored bin reads back rotation 30

### Requirement: A stored bin rebuilds the same STL

A stored bin's grid, options and placements posted back to `POST /api/bins/layout` MUST answer
the same `x-sporvaerk-volume-mm3`, `-triangles` and `-grid` as the original layout did.

#### Scenario: The round trip proves the stored bin

- **WHEN** a stored bin is replayed through `/api/bins/layout`
- **THEN** its volume, triangle count and grid equal the first answer's

### Requirement: A tool is trashed, restored and purged over HTTP

`POST /api/tools/{id}/trash` MUST answer 204 and hide the tool from `GET /api/tools` while
`GET /api/tools?trash=1` lists it; `POST /api/tools/{id}/restore` MUST answer 204 and return
it; an unknown id MUST be 404. `DELETE /api/tools/{id}` MUST stay the permanent purge and
`POST /api/tools/trash/empty` MUST purge every trashed tool and answer `{"purged": n}`.

#### Scenario: Trash, restore and purge round trip

- **WHEN** a tool is trashed, listed as active and listed as trash, restored, then trashed and
  deleted
- **THEN** the active list loses it, the trash list holds it, restore brings it back, and the
  delete answers 204 with a 404 on the next read

#### Scenario: Emptying the trash answers the count

- **WHEN** two tools are trashed and the trash is emptied
- **THEN** the answer is 200 with `purged` 2 and only the untrashed tool remains active

#### Scenario: An unknown tool id is 404 on the trash and restore routes

- **WHEN** trash and restore are posted for an id that does not exist
- **THEN** both answer 404

### Requirement: A tool's name is changeable in place

`sporvaerk-store` MUST change a tool's stored name in place, `POST /api/tools/{id}/name` MUST
store the trimmed name and answer 200 with the updated tool, a blank name MUST be 409, and an
unknown id MUST be 404. A trashed tool MUST rename too.

#### Scenario: A tool is renamed and the list carries the new name

- **WHEN** a stored tool `old` is renamed to `new`, read back from `get_tool` and listed
- **THEN** the id is unchanged and every read carries `new`

#### Scenario: A renamed tool over HTTP keeps its id and trims the name

- **WHEN** `{"name": "  new name  "}` is posted to a stored tool's `/name` route
- **THEN** the answer is 200 with `name` `new name` and the same id, `GET /api/tools` lists
  the new name, a blank name is 409 and an id of 9999 is 404

#### Scenario: A trashed tool's rename shows in the trash list

- **WHEN** a trashed tool is renamed
- **THEN** `list_trashed` carries the new name and `list_tools` is still without it

### Requirement: A traced outline lands plumb

A trace MUST straighten the ring's long axis onto the nearer of horizontal and vertical from
the area second moments of the filled ring (holes subtracted). The correction MUST be in
(−45°, 45°], and a ring whose axis ratio is below 1.1 MUST be left alone. Ring, holes and
symmetry axis turn by that angle before centring, so `origin_mm` stays on the tool. Every
traced outline MUST report `aligned_deg` in degrees.

#### Scenario: A tilted bar is straightened and reports its angle

- **WHEN** a 20° tilted bar mask is traced
- **THEN** `aligned_deg` is about −20, the ring comes back wider than it is tall, and a second
  measurement of the ring is ~0

#### Scenario: An already-plumb bar is left alone

- **WHEN** an axis-aligned rectangular mask is traced
- **THEN** `aligned_deg` is 0 and the ring keeps its width and height

#### Scenario: A square reports no rotation

- **WHEN** a square mask is traced
- **THEN** `aligned_deg` is 0.0 — a square has no long axis

### Requirement: The plumb angle is fixed at the trace

`POST /api/traces/{id}/trace` MUST store the largest outline's `aligned_deg` on the session;
`POST /api/traces/{id}/smooth` MUST reuse that stored angle instead of re-measuring it, and
`POST /api/traces/{id}/outline` (a hand edit) MUST leave it unchanged.

#### Scenario: A re-smooth keeps the stored angle

- **WHEN** a traced session is re-smoothed at another level
- **THEN** its `aligned_deg` is exactly the value the trace reported

#### Scenario: A hand edit keeps the stored alignment

- **WHEN** the outline is replaced by hand
- **THEN** the session's `aligned_deg` is unchanged

### Requirement: A stored bin keeps its padding

A stored bin MUST keep its `padding` (mm) beside its other options: `create_bin`, `get_bin`,
`list_bins` and `replace_bin` MUST round-trip it, and a `bins` migration MUST add the column
with default 0 so a row stored before it reads 0. A bin body without `padding` MUST store 0.

#### Scenario: Padding round trips through the store

- **WHEN** a bin is stored with padding 2 and read back, and a bin is stored without it
- **THEN** the first reads `padding` 2 and the second reads `padding` 0

### Requirement: A bin's outer margin is a route option and a stored column

`POST /api/bins/layout`, `/api/bins/nest`, `/api/tools/{id}/bin` (query) and `POST|PUT
/api/bins` MUST accept `margin_mm`, default it to 5 mm, and refuse a negative or non-finite
value with 409. The layout route MUST pull each placement's pocket bounding box into the
interior and report the pulled centres in `x-sporvaerk-placements`. A stored bin MUST keep
`margin_mm` in a `bins` column defaulting to 5.

#### Scenario: A placement outside the margin is pulled in

- **WHEN** a 40 × 20 tool (clearance 1) is placed at x = 2 in a 2 × 1 bin with no margin named
- **THEN** `x-sporvaerk-placements` reports its centre at x = 26 (5 + half the 42 mm pocket)
  and the answer is watertight

#### Scenario: A margin below the wall rule keeps the wall rule

- **WHEN** the same placement is sent with `margin_mm: 0` and the lip off
- **THEN** the centre is pulled to x = 22.6 (1.6 + half the pocket)

#### Scenario: A negative margin is refused

- **WHEN** a layout, nest, single-tool or stored-bin request carries `margin_mm: -1`
- **THEN** the answer is 409

#### Scenario: A stored bin keeps its margin

- **WHEN** a bin is stored with `margin_mm: 8`, replaced with 3 and read back
- **THEN** it reads 8 and then 3, and a row written before the column reads 5

### Requirement: The layout route enforces the tool margin

`POST /api/bins/layout` MUST keep every placement's margin footprint — its pocket grown by
`padding / 2` — inside the interior and clear of every other pocket, shifting the placements
and reporting the shifted centres in `x-sporvaerk-placements`. A layout whose tools cannot
keep the margin MUST answer 409. The `?rings=1` answer MUST carry each pocket's margin ring.

#### Scenario: Two tools touching are pushed to the margin

- **WHEN** two 40 x 20 tools (clearance 1) sit at y 21 and y 43 in a 2 x 2 bin with padding 5
- **THEN** the second centre is reported at y 48 and the first stays at 21

#### Scenario: The margin holds a tool off the wall keep-out

- **WHEN** a 40 x 20 tool (clearance 1) is placed at x 2 in a 2 x 1 bin with padding 5
- **THEN** its centre is reported at x 28.75 (5.25 + 2.5 + half the 42 mm pocket)

#### Scenario: A margin that cannot fit is refused

- **WHEN** two 40 x 20 tools are placed in a 1 x 1 bin with padding 5
- **THEN** the answer is 409

#### Scenario: The rings answer carries the margin ring

- **WHEN** a layout is asked for with `?rings=1` at padding 5
- **THEN** each pocket carries a `margin` ring the pocket's own size plus 5 mm

### Requirement: The layout route carries pinned channels

`POST /api/bins/layout` MUST carry every channel pinned to a placed tool by the tool's
resolved shift (the rigid motion from the requested placement to the resolved one, rotation
delta included), and MUST clear the pin of a channel whose tool is not on the board. The
stored bin and the `?rings=1` answer MUST keep `pinned_to`.

#### Scenario: A channel pinned to a tool pulled off the wall rides the shift

- **WHEN** a 40 x 20 tool at x 2 with a channel pinned 10 mm to its right is laid out at
  padding 5
- **THEN** the tool resolves to x 28.75 and the channel's centre is 38.75

#### Scenario: A pin to a missing tool is cleared

- **WHEN** a channel is pinned to tool 999 and the board holds only another tool
- **THEN** the channel comes back with `pinned_to` null

### Requirement: Bins carry their labels through the API and the store

`POST /api/bins/layout` and `POST`/`PUT /api/bins` MUST accept `labels` (a `Label` array) and
hand them to the bin build; a stored bin MUST keep them (`bins.labels`, a JSON array) and
return them.

#### Scenario: A stored bin keeps its labels

- **WHEN** a bin is saved with a label
- **THEN** the stored bin returns the same label

#### Scenario: The layout route builds the labels

- **WHEN** a layout is requested with labels
- **THEN** the STL carries them raised or engraved

#### Scenario: A layout label reaches the STL

- **WHEN** a layout is requested with a raised label and again with an engraved one
- **THEN** the raised answer's volume is larger and the engraved one's smaller than with no label

### Requirement: A label keeps the wall keep-out like a channel

`POST /api/bins/layout` MUST clamp every label's anchor into the wall keep-out with the same
rule channels use: the anchor plus the text's half-extents (`label_extents`, rotated) stays
`inset + clearance + padding` from the wall via `channel_centre_bounds`. `?rings=1` MUST
return the clamped labels, and the UI MUST adopt them.

#### Scenario: A label near the wall is pulled inside the keep-out

- **WHEN** labels sit at x 2 with the margin rule at 11 mm
- **THEN** the answered anchor is 11 + the label's half-width

#### Scenario: The rings answer carries the clamped labels

- **WHEN** a layout is asked for with labels and `?rings=1`
- **THEN** the answer's `labels` array holds the clamped anchors

### Requirement: The layout route keeps labels out of the tool margin

`POST /api/bins/layout` MUST clamp label anchors into the wall keep-out (the channel rule)
and then keep each label out of every pocket's margin ring with `label_shifts`, the pockets
being the anchors. A label that cannot be settled MUST answer 409. `?rings=1` MUST return the
resolved labels.

#### Scenario: A label on a pocket gives way

- **WHEN** a label sits on a tool's pocket at padding 5 in a 3 x 2 bin
- **THEN** the answered label sits clear of the pocket's margin ring

#### Scenario: A label that cannot keep the margin is refused

- **WHEN** a 30 mm label sits on the only pocket of a 2 x 1 bin
- **THEN** the answer is 409

# Milestones

One at a time, in dependency order. A milestone is reached when every acceptance command
passes on the delivering commit and the change is archived; a claim without a command is unproven.
Proving commands that name attributes not yet in the flake (`packages.tracefinity`, `checks.e2e-tracefinity`)
are expected to fail with `attribute missing` until the task that creates them lands.

## M0 — Plan (this commit)

**Goal:** a committed plan grounded in research, with decisions and proof commands.
**Deliverables:** `README.md`, `DECISIONS.md`, `ARCHITECTURE.md`, `MILESTONES.md`,
`RESEARCH.md`, `docs/workflow.md`, `docs/research/*` (five reports), dotfiles; `git init` and
one commit.
**Acceptance:** `git log --oneline` shows the plan commit; `ls docs/research` lists the five
reports; every milestone below names at least one command.
**Size:** S. **Depends:** nothing.

## M1 — Sporvaerk runs Tracefinity (CPU, offline after build)

**Goal:** the new flake exists with its gate, and `nix run .#tracefinity` serves the tracing
UI from the WSL guest, tracing a real photo with a local ONNX model without touching the
network.

**Research inputs:** `docs/research/tracefinity-packaging.md` (build steps, model URLs/md5,
storage layout, three-process topology, gotchas §8), `docs/research/amd-rocm-wsl.md` §5.

**Deliverables:**
- Flake skeleton: `flake-parts`, nixpkgs pinned, `systems = [ "x86_64-linux" ]`, `nix/`
  modules for packages, apps, checks, devshell, hooks, treefmt, shape; `git-hooks.nix`
  pre-commit (line endings `--fix=lf`, whitespace, large files); `apps.openspec` from
  `pkgs.openspec`; `openspec/` bootstrapped with `project.md` carrying the standing decisions.
- `packages.tracefinity`: Tracefinity 0.12.0 source (`fetchFromGitHub`, tag `0.12.0`),
  python312 environment (nixpkgs packages; `manifold3d` pinned `<4`; no torch, no
  transparent-background, no inspyrenet), Next standalone build from `frontend/pnpm-lock.yaml`
  with `pnpm_10` and node 24 (`NEXT_PUBLIC_API_URL=""`, `NEXT_TELEMETRY_DISABLED=1`), nginx
  config carrying `client_max_body_size 25m` and the 120 s `/api/` timeout, launcher script
  (`writeShellApplication`) that seeds the model FODs into the state dir, starts uvicorn on
  127.0.0.1:8000, node on 127.0.0.1:3001 and nginx on a choosable port, traps exit to kill
  all three, and answers `--help` without starting anything.
- `packages.tracefinity-models`: `u2netp.onnx`, `isnet-general-use.onnx`,
  `birefnet-general-lite.onnx` as fixed-output derivations, sha256 computed once at pin time
  and cross-checked against the upstream md5s.
- State layout: `--data-dir` (default `${XDG_DATA_HOME:-~/.local/share}/sporvaerk`) with
  `storage/` (`STORAGE_PATH`), `.u2net/` (`U2NET_HOME`), `numba/` (`NUMBA_CACHE_DIR`), `home/`
  (`HOME`); `AUTH_MODE=native`, `TRACEFINITY_ONNX_PROVIDER=cpu`, `TRACERS=isnet,birefnet-lite`,
  `STL_GENERATION_CONCURRENCY=1`.
- Fixtures: one calibration photo (A4 sheet, tool on it, known caliper length) and its
  expected outline checks; a short `docs/usage-tracefinity.md`.
- OpenSpec change `m1-tracefinity-package` with a spec delta for the `tracefinity` capability
  (service surface, state contract, offline boot, model seeding, health) and `tasks.md` with
  an evidence row per task.

**Acceptance:**
1. `nix flake check --keep-going` exits 0 and prints a check count ≥ 6 on `x86_64-linux`;
   `nix eval --json .#checks.x86_64-linux --apply 'cs: builtins.length (builtins.attrNames cs)'`
   agrees with the printed count.
2. `nix build .#packages.x86_64-linux.tracefinity` builds with the network off after the
   FODs are in the store; `nix path-info` shows the three model hashes.
3. `nix run .#tracefinity -- --help` prints usage and exits 0, and `pgrep -f` finds no
   `uvicorn|server.js|nginx` started by it.
4. `checks.e2e-tracefinity` (Nix sandbox, no network) boots the stack on loopback against a
   fresh state dir, creates an admin through `python -m app.cli create-admin`, uploads the
   fixture photo, requests a trace with `isnet`, and asserts a saved tool with a closed polygon
   of ≥ 3 vertices; requests a bin and asserts a non-empty STL that passes a manifold check.
5. `curl -s http://127.0.0.1:<port>/api/auth/status` answers `setup_required: true` on a fresh
   dir and the UI page returns HTML.
6. Leak check: after the e2e run, the state dir holds no files outside the documented layout.

**Size:** L. **Depends:** M0.

## M2 — Outlines → drawer-fit foam cut sheet (`outline2foam`)

**Goal:** given one or more closed outline SVGs and a measured drawer, produce a 1:1 cut
sheet to lay on shadowfoam and cut, on a grid or free-placed, with fit clearance and optional
second contour for a router bevel.

**Research inputs:** `docs/research/gridfinity-foam.md` §0 (what Tracefinity lacks), §4
(Shadow Foam method: 90° scalpel, ≥ 5 mm spacing, ~10 mm base), §5.

**Deliverables:** `packages.outline2foam` + `apps.outline2foam` (`--drawer WxH`, `--thickness`,
`--clearance 0.4`, `--spacing >=5`, `--bevel none|45`, `--out sheet.dxf sheet.svg`, outline
files or a Tracefinity storage dir); shapely offset/cleanup, ezdxf layers `panel`, `pocket`,
`label`; JSON manifest of placed polygons in mm; tests: round-trip read-back asserting pocket
area and bounding box within 0.01 mm, a packing test that two tools of known size fit a known
drawer, and a refusal test for a tool larger than the drawer.

**Acceptance:**
1. `nix build .#checks.x86_64-linux.unit-outline2foam` passes.
2. Fixture run emits DXF + SVG; re-reading with ezdxf gives one `panel` rectangle of exactly
   the drawer size and one closed `pocket` per input outline, at 1:1 mm.
3. The manifest's per-pocket area equals the shapely-buffered polygon area within 0.01 mm².
4. An oversized tool exits non-zero naming the tool and the drawer.

**Size:** M. **Depends:** M0 (fixture outlines from M1 make it real).

## M3 — Outline → Gridfinity bin (`outline2bin`, conditional)

**Goal:** a bin with a traced pocket, generated headlessly from our own outline library, if
M2 shows Tracefinity's bin export cannot meet the drawer layout (size, placement, pocket
direction).

**Research inputs:** `docs/research/gridfinity-foam.md` §1 (wromijn block Apache-2.0;
kennetek `cut_move` MIT), §2 (`openscad-unstable` headless-proven).

**Deliverables:** `packages.outline2bin`; upstream `.scad` as a flake input (not vendored);
`openscad-unstable -D … -o bin.stl`; tests with manifold3d/trimesh asserting the mesh is
watertight and matches the requested grid units within 0.5 mm.

**Acceptance:** `nix build .#checks.x86_64-linux.unit-outline2bin`; fixture outline →
`bin.stl`, `trimesh.load(..., force='mesh').is_watertight is True`; bounding box matches
`[42·w, 42·d, height]` ± tolerance. **Falsifier:** if the M4 layout never needs it, close
this milestone unbuilt and say so in a decision row.

**Status: closed unbuilt.** Measured after M4: the planner's `bin_cells` matches Tracefinity's
own auto-sizing (`_build_bin_from_tools`) and `e2e-tracefinity` asserts the live API returns
the same grid the planner predicts for the traced fixture; Tracefinity bins accept several
tool ids, so per-tool and multi-tool bins are covered upstream. Decision row O6 in
`DECISIONS.md`.

**Size:** M. **Depends:** M0. **Not before:** M2.

## M4 — Drawer layout planner

**Goal:** drawer dimensions + chosen tools → a layout: gridfinity cells to fill with bins and
the remaining area as a foam panel, exported as JSON and as the M2 sheet.

**Research inputs:** `docs/research/gridfinity-foam.md` §3 (andymai layout tool schema, AGPL —
read the schema, do not copy code), §5.

**Deliverables:** `apps.layout` (`--drawer WxHxD`, `--tools <tracefinity storage>`,
`--sheet-max WxH`, `--out layout.json`); JSON schema documented in `docs/usage-layout.md`;
optional import of a layout JSON compatible with the existing web tool where the schema allows.

**Acceptance:** unit check for a 500×400×60 mm drawer with three fixture tools; JSON validates
against the documented schema; the foam part fed to `outline2foam` reproduces the same pocket
count; a drawer too small for the assigned bins is refused by name.

**Size:** M. **Depends:** M2 (and M3 if bins are generated).

## M5 — SolidCraft and the assistant model

**Goal:** SolidCraft packaged from its upstream flake, driven headlessly, and a measured
choice of the model that drives its MCP server.

**Research inputs:** `docs/research/solidcraft.md` (TL;DR, §4 MCP transports/tools, §6
benchmark #4851, §8 Nix specifics), `docs/research/amd-rocm-wsl.md` §6.

**Deliverables:**
- `inputs.solidcraft` pinned to tag `v0.68.0` (`inputs.nixpkgs.follows = "nixpkgs"`);
  `packages.solidcraft-cli`, `apps.solidcraft-cli`; `DO_NOT_TRACK=1`,
  `SOLIDCRAFT_UPDATE_CHECK=0` in the wrapper.
- Hermes MCP client entry for `solidcraft-cli mcp --headless` (stdio), recorded in
  `docs/usage-solidcraft.md` with the `--allow-path` scope.
- A scripted proof: headless command script builds a parametric shadowbox enclosure from a
  drawer size (W, D, H, wall thickness, foam depth) and exports STL; STL checked by trimesh
  (watertight, bounding box = parameters).
- A model comparison recorded in the change's `design.md`: `solidcraft-cli bench-assistant`
  on the pinned version with (a) Surplus `deepseek-v4.1-flash` via an OpenAI-compatible
  endpoint and (b) the best local GGUF that fits 16 GB (Muse Glimmer 30B Q3-class or
  Qwen3.8 27B Q3-class); pass rate, wall time, cost.

**Acceptance:** `nix build .#packages.x86_64-linux.solidcraft-cli`; `solidcraft-cli --version`
prints `0.68.0`; MCP smoke test lists the default tool set (`find_commands`, `call_command`,
`batch`, `measure`, `inspect_design`, …) on stdio; the shadowbox export check passes; the
benchmark table is in `design.md` with a chosen model row.

**Size:** L (first Rust build is long). **Depends:** M0; the benchmark row is independent of
M1–M4.

**Status (done):** `packages.solidcraft-cli` / `apps.solidcraft-cli` are the pinned
v0.68.0 release CLI tarball (source build OOMs this host — see `DECISIONS.md`),
`checks.solidcraft-mcp` proves the stdio MCP handshake and ten-tool list, and
`checks.unit-solidcraft-shadowbox` proves the parametric shadowbox export
(`examples/shadowbox.json`). The assistant model is chosen: the orchestrator stays
`deepseek-v4.1-flash-1214` and the SolidCraft assistant is `deepseek-v4.1-flash-1017` (12/12
on SolidCraft's v2 bench, native tool calls, $0.0345 / $0.161 realised per M) — see O8 in
`DECISIONS.md` and `docs/usage-solidcraft.md`. **Measured on our pin (0.68.0, `bench-assistant`
v1, 2026-12-20): 1017 scored 11/11 in 304 s on the CAD-only key via `scripts/auth-proxy.py`
(bench-assistant creates a keyless agent, and the keyed endpoint needs the proxy); 1214 was
refused at the key's original 70 % discount floor (503 `minimum_discount_supply_cooldown`).
After the owner lowered the floor to 65 %: 1214 11/11 in 117 s and 1017 11/11 in 284 s —
tied on v1, 1214 2.4× faster; assistant stays 1017 for #4851's 12/12 v2 result.**

## M6 — Local LLM on the RX 9070 XT (decide host, then wire)

**Goal:** one local OpenAI-compatible endpoint on the 9070 XT, used by Tracefinity tool naming
and available to SolidCraft.

**Research inputs:** `docs/research/amd-rocm-wsl.md` §2 (ROCDXG/`librocdxg`, dzn failure),
§3 (`llama-cpp-vulkan` vs `llama-cpp-rocm`), §6 (what fits 16 GB).

**Deliverables (either route, chosen by measurement):**
- Route A — WSL: a `librocdxg` derivation spike (`rocdxg-roct` .deb or source) + `llama-cpp-rocm`
  (or Vulkan via dzn if it starts working); check that `HIP_VISIBLE_DEVICES`/device listing
  shows the GPU and a 7B Q4 run reports GPU layers offloaded.
- Route B — Windows: llama.cpp Vulkan release on the host, bound to loopback (or the WSL host
  address), reachable from the guest; no Nix packaging for the server, only the client config.
- Wrapper/app `sporvaerk.llm` documenting the endpoint; `services.ollama` module text for
  phoenix if Route A works.
- Wire `TOOL_LABEL_PROVIDER=ollama` into the Tracefinity launcher once the endpoint answers.

**Acceptance:** a recorded `llama-bench` (or equivalent) table showing prompt/decode tok/s on
GPU vs CPU baseline for the same 7B Q4 GGUF in this guest; `curl /v1/models` from WSL answers;
one Tracefinity trace produces a model-suggested tool name. **Falsifier:** if neither route
gives a GPU-backed endpoint, record "local LLM unavailable in this guest; CPU baseline only"
as a decision and close.

**Size:** M–L (spike). **Depends:** M1 (client), M5 (SolidCraft consumer).

**Status (done, Route B):** guest has no `/dev/kfd`, no Vulkan driver (`vulkaninfo` "Found
no drivers!"), `librocdxg` not in nixpkgs → Route A blocked. Windows host llama.cpp Vulkan
(b13547) sees the RX 9070 XT: `llama-bench` Qwen3-VL-4B Q4_K_M Vulkan pp512 7438.50 ± 146.34,
tg128 194.26 ± 0.29 t/s vs CPU 426.69 ± 5.34 / 23.69 ± 0.07 (17.4× / 8.2×). `curl
/v1/models` from WSL 200; Tracefinity naming (openrouter provider → llama-server) saved
`t-shaped tool` for the fixture photo; `packages.llm-check` + `docs/usage-llm.md` added.
SolidCraft assistant stays hosted (O8) until a local model passes `bench-assistant`.

**Owner decision (2026-12-20): the endpoint is not kept for tool naming.** Tracefinity's
bundled models only trace masks; names are set manually in the Tool editor or by Hermes from
the photo. `tracefinity-local` and its check were removed, `llama-server` is stopped, and the
endpoint stays an unused, measured spare (`packages.llm-check`, `docs/usage-llm.md`, files at
`C:\Users\Storm\llm cpp tracefinity\` — deleted by the owner 2026-12-20; the docs keep the
recipe and hashes).

## M7 — RealityScan handoff (Windows) and phoenix integration

Two independent closing pieces.

**M7a — scan handoff.** Folder contract (`scans/<name>/photos/` in, `scans/<name>/mesh/` out),
a Windows-side `.cmd` using `RealityScan.exe -headless` with `-exportModel` params, and a
`sporvaerk mesh-check` command (trimesh: watertight?, bounding box in mm, triangle count) run
in the guest on the exported mesh. Acceptance: one real scan exported and `mesh-check` prints
its measurements; a scale bar or typed distance is recorded in the folder's `meta.json`.
**Research inputs:** `docs/research/realityscan.md` §4–6.

**Parked (owner, 2026-12-20):** RealityScan work is paused while the Tracefinity +
SolidCraft combination is built; task 1.6 (one real scan) stays blocked (D17).

**Status (M7a, software done 2026-12-20; acceptance blocked on photos):**
`packages.mesh-check` / `apps.mesh-check` (`checks.unit-meshcheck`),
`scripts/realityscan-export.cmd` + `scripts/realityscan-export.obj.xml`
(`checks.unit-realityscan-cmd`), `docs/usage-realityscan.md`. The scan folder
`~/tools-data/scans/bahco-4130` holds the five catalogue photos and `meta.json` with
`typed_distance` 120 mm. Measured on RealityScan 2.2.0.119430: the console-suppression
flags abort with 0x80070057; `-headless -newScene -addFolder … -align` runs, but
the five studio product shots reconstruct in 0.29 s to no component, so
`calculateNormalModel` fails 0x5051 — the "one real scan exported" acceptance needs
~30–60 overlapping photos around the tool.
The GUI could not open a `\\wsl.localhost\...` scan folder either (owner report),
so `realityscan-export.cmd` now stages a `\\` path to `%LOCALAPPDATA%\sporvaerk\scans\<name>`,
runs there, copies `mesh\` and `scan.rsproj` back and removes the staging (stub-`REALITYSCAN_EXE`
run, D16).

**M7b — phoenix.** `inputs.sporvaerk.url = "github:washedupdeveloper/sporvaerk?ref=main"` in phoenix;
a NixOS module in `sporvaerk` (`nixosModules.tracefinity`) with `StateDirectory=tracefinity`,
model seeding, `After=network.target`, readiness on `/health`; installed through phoenix's
existing module axis (read phoenix `AGENTS.md` first). Acceptance: `nixos-rebuild build` on
`workstation` shows the unit; after switch `systemctl is-active sporvaerk-tracefinity` is
`active` and `curl http://127.0.0.1:3000/api/auth/status` answers.

**Status (M7b, done 2026-12-20):** `nixosModules.tracefinity` in sporvaerk (`checks.unit-nixos-module`);
phoenix pins the flake as input `sporvaerk` (`github:washedupdeveloper/sporvaerk?ref=main`,
nixpkgs followed) and enables `services.sporvaerk.tracefinity` on `workstation` (phoenix commit
`2348187` on branch `change/2026-12-20-tracefinity-service`). Field fix: the unit needed
`environment.HOME` — `DynamicUser` sets none and the launcher expands `$HOME` before
`--data-dir` is parsed (`f6ac7e4`). Measured after `nixos-rebuild switch`: `systemctl is-active
sporvaerk-tracefinity` -> `active`; `curl http://127.0.0.1:3000/api/auth/status` ->
`{"mode":"native","setup_required":true,"authenticated":false}` HTTP 200; the model weights are
seeded under `/var/lib/tracefinity/.u2net/models/`. **M7a still open.**

**Size:** S + M. **Depends:** M1 (M7b), hardware (M7a).

## M8 — Outline → SolidCraft tray (Gridfinity bin via the pinned plugin)

**Goal:** close the Tracefinity + SolidCraft seam (owner choice: option A, existing plugin):
one or more traced outlines become a printable, editable SolidCraft bin with the pockets cut.

**Deliverables:** `packages.outline2tray` / `apps.outline2tray`; `packages.gridfinity-plugin`
(FOD, `tharje/gridfinity-solidcraft` 1.7.6 zip); `checks.unit-outline2tray`,
`checks.e2e-outline2tray`; `docs/usage-tray.md`.

**Status (done 2026-12-20):** `src/outline2tray/` reuses `outline2foam`'s SVG reader and shelf
packer; the bin comes from the plugin's `bin` entry (Solid, stacking lip, centred with
`At the position`), the pocket sketch sits on the solid top (`height_units × 7` mm) and one cut
extrude removes `Σ area × depth` (measured: `v_bin − v_design` = `Σ pocket area × 12 mm` within
0.05 mm³; 100 × 40 mm fixture → 2 × 3 cells, 3 units, STL watertight, bbox 83.5 × 125.5 × 25.1
mm). Two parent bugs were measured and fixed before the checks passed: `insert_svg` flips SVG
y (a pocket written +y mirrored the loop, 27 625.8 vs 49 069.5 mm³ removed — `pocket_svg` now
writes −y) and clips to the viewBox (padded 1 mm). `plugin check --json` has no archive hash:
the install dry-run supplies `approval` and `archive`. Plugin zip hash
`sha256-20kqiYmoyNls+voKZr5HlTQeDgUw+qjZYKlui9wr88w=`.

**Size:** M (the plugin does the bin). **Depends:** M1 (outlines), M5 (SolidCraft CLI).

## M9 — Tray → shadow foam (`tray2foam`), and the Bahco 4130 end-to-end run

**Goal:** the same tray rebuilt as foam: `tray2foam` reads an `outline2tray` output directory
and writes the `outline2foam` cut sheet — panel = the bin's outer footprint (the foam block
replaces the printed bin), pockets = the bin's pockets at the tray's positions, cut to the
bin's pocket depth.

**Deliverables:** `packages.tray2foam` / `apps.tray2foam`, `checks.unit-tray2foam`
(13 scenarios); `docs/usage-tray2foam.md`; the real run recorded in `docs/usage-tray.md`.

**Status (done 2026-12-20):** `src/tray2foam/` reverses `pocket_svg`'s y-negated
pocket-centre coordinates with the lip margin and reuses `outline2foam.sheet` (DXF, SVG check
strip, manifest); refuses `--foam` not thicker than the pocket (exit 1), notes base < 10 mm,
refuses a `bbox_mm` that disagrees with its own pocket SVG (exit 2). Real run on the Bahco
4130 photo: Tracefinity (isnet 1.81 s / birefnet-lite 14.06 s, IoU 0.811 vs the photo's alpha
silhouette after scaling to the 120 mm spec length) → `outline2tray` 3 × 4 cells, 4 units,
125.5 × 167.5 × 28 mm, pocket 21 mm deep (area 2575.05 mm²), STL watertight, bbox
125.5 × 167.5 × 32.1, `bin.sc` 520 638.44 mm³ (+ pocket = 574 714.43) → `tray2foam --foam 30`
→ panel 125.5 × 167.5, pocket bbox [7.6, 7.6, 89.37, 128.40], base 9 mm noted.

**Size:** S. **Depends:** M8 (the tray), M2 (the sheet format).

## M10 — No login on the local service (open auth mode)

**Goal:** Tracefinity on this workstation is a single-user loopback tool; drop the email and
password.

**Deliverables:** `services.sporvaerk.tracefinity.authMode` (`open` default, `native`
available) in `nix/tracefinity-module.nix`; the launcher no longer pins `AUTH_MODE=native`
(it defaults to native when the env is unset; the module sets the env); `checks.unit-nixos-module`
asserts both values; docs.

**Status (done 2026-12-20):** Tracefinity 0.12.0 has no mailer at all — the email is a
normalised login key, accounts exist for storage namespaces/admin/TOTP, and open mode serves
`default` directly with no redirect (the frontend only gates on `mode === "native"`). The
placeholder account from the M9 trace run was removed from the state dir; the unit runs with
`AUTH_MODE=open`, `/api/auth/status` reports open and `GET /api/tools` answers without a
cookie. `native` remains one option away for anyone who wants the login back.

**Size:** XS. **Depends:** M7b (the service).

## M11 — BiRefNet Lite as the default tracer

**Goal:** the default local tracer is the best one packaged for this CPU-only host.

**Deliverables:** `TRACERS="birefnet-lite,isnet"` in `nix/tracefinity-launcher.sh` (order =
primary tracer); `checks.tracefinity-surface` greps it; `e2e-tracefinity` asserts
`GET /api/api-keys` reports `BiRefNet Lite` and `tracers[0].id == "birefnet-lite"`; docs and
`openspec/project.md`.

**Status (done 2026-12-21):** Tracefinity takes its default tracer from
`settings.available_tracers[0]`, i.e. the first id in `TRACERS`, and the UI preselects the
same list's first entry (unless the browser has a saved preference). With `birefnet-lite`
first, a trace request without a `tracer` field — and the UI's default — is BiRefNet Lite;
`isnet` remains explicitly requestable. The earlier default was `isnet` (the weaker model).

**Size:** XS. **Depends:** M1 (packaging).

## Dependency graph

```
M0 ──▶ M1 ──▶ M2 ──▶ M4
 │      │       └──▶ M3 (conditional; falsifier: M4 never needs it)
 │      ├──▶ M6 (endpoint; wired to M1)
 │      ├──▶ M7b (phoenix module)
 │      └──▶ M7a (scan handoff, needs hardware)
 └──▶ M5 (SolidCraft + assistant benchmark) ──▶ M6 (assistant consumer)
```

## Research → decision traceability

| Milestone feature | Decision | Source |
| --- | --- | --- |
| Source package, CPU-only, `isnet,birefnet-lite` | D3, D4 | `tracefinity-packaging.md` §1–2, §8; `amd-rocm-wsl.md` §5 |
| Model FODs and seeding | D5 | `tracefinity-packaging.md` §3 |
| Three-process launcher, state layout | — | `tracefinity-packaging.md` §4–5, §8 |
| Windows-only RealityScan, folder handoff | D7 | `realityscan.md` §2, §5 |
| SolidCraft flake input, CLI MCP | D8 | `solidcraft.md` §8, §4 |
| Assistant model benchmark | O8 | `solidcraft.md` §6 |
| Local LLM deferred; vulkan default | D6, O7 | `amd-rocm-wsl.md` §2–3, §6 |
| Foam sheet artifact, clearance, bevel option | D2, O5 | `gridfinity-foam.md` §0, §4, §5 |
| No STEP from own code | D10 | `gridfinity-foam.md` §1–2 |
| OpenSpec + gate | D9 | `README.md`, phoenix `AGENTS.md` |

## M12 — Tracefinity bin layout helpers (done)

- `patches/tracefinity-bin-layout.patch`: quarter-turn rotation snapping + live degree readout
  (bin editor and tool editor), sidebar **Padding** slider and **Nest tools** button,
  `POST /api/bins/{id}/nest`, `BinParams.nest_padding` in auto-size.
- Checks: `unit-tracefinity-nesting` (pytest), `unit-tracefinity-frontend` (vitest),
  `tracefinity-surface` greps, `e2e-tracefinity` nest scenario.
- Measured on the 2101G + 4130 pair: padding 0 → 4×3 (12 cells, rotations 180°/0°),
  padding 1–3 mm → 5×3 (15 cells), 0.15 s; the hand layout was 4×5 (20 cells).

## M13 — Padding means a rib around each pocket (done)

- The first Nest implementation measured padding from the raw outline and doubled it between
  tools; with smoothing on, the generated STL pockets were 3.99 mm apart at padding 5.
- Fix: pack the cut pocket (smoothed outline + clearance), footprint = pocket ⊕ padding/2,
  grid = pocket span + 2·inset + 2·padding + 0.5; route packs the library outline at angle 0
  (idempotent, reload-exact). Canvas: pocket band, keep-out halo, padding boundary, drag
  clamp, violation banner, auto re-nest on a padding/clearance change.
- Measured: cut-pocket gap 2.043 mm at 2 mm padding; 5.37 mm at clearance 5 / padding 5.

## M14 — Auto-size resizes the grid, never the tools (done)

- With auto-size on, the render-time pass recentred the layout (grid from the bbox span, then
  a shift), so a tool released against the padding boundary jumped back and the other tool
  moved with it.
- Fix: `requiredGridUnitsForExtent(maxX, inset + clearance + padding)` sizes the grid from the
  far extents; the centring pass is removed. `page.test.tsx` is now part of
  `unit-tracefinity-frontend` and proves a hand-placed tool is saved untouched.

## M15 — Most efficient layout: the smallest container, wide or tall (done)

- **Optimise layout** in the sidebar (with a Wide/Tall choice): the server scans candidate
  grids from the fewest cells up (then perimeter) and keeps the first box the pockets pack
  into, with the padding rib, clearance, wall inset and grid limits in force at that
  moment. `POST /api/bins/{id}/optimise`.
- `nesting.py` `optimise_placed_tools`: bottom-left backtracking on contact positions with a
  deterministic placement budget; constraint shape = cut pocket ∪ outline grown by
  clearance; box keeps the 0.5 mm auto-size margin; falls back to the Nest layout (turned a
  quarter turn when the shape asks) when the budget runs out.
- Measured: 3 rect tools nest 4×4 (16 cells) → optimise 5×3 (15) / 3×5; real 2101G + 4130
  pair keeps Nest's cells with a shape choice: 4×3 ↔ 3×4 (p0), 5×3 ↔ 3×5 (p2),
  5×4 ↔ 4×5 (c5/p5), `layout_violations == []`.

## M16 — The web UI is branded sporvaerk (done)

- The HTML `<title>` and header brand, the setup heading (`Welcome to sporvaerk`), the login
  copy (`Sign in to your sporvaerk account.`) and the unreachable-server notice now say
  sporvaerk instead of Tracefinity; internal keys, the drag MIME type, download file names
  and the upstream docs URL stay `tracefinity`.
- New `patches/tracefinity-brand-sporvaerk.patch` on top of the bin-layout patch; the
  surface check greps `Welcome to sporvaerk` and fails if any `Tracefinity` is left in the
  built frontend; `AuthGate.test.tsx` runs in `unit-tracefinity-frontend`; e2e checks the
  served `/setup` and `/login` HTML.

## M17 — The app carries the sporvaerk logo (done)

- Header brand and browser icons are now the supplied sporvaerk wrench logo: `icon-96.png` in
  the header, `favicon.ico` (16/32/48) + `favicon-32.png` for the tab, `apple-touch-icon.png`
  for touch devices; the upstream `favicon.svg` is deleted.
- `assets/logo/` holds the derived icons and the supplied original (`logo-source.jpg`);
  `frontendSrc` installs the four icons into `public/`; new patch
  `patches/tracefinity-logo-sporvaerk.patch` edits `layout.tsx` and removes `favicon.svg`.
- Checks: `tracefinity-surface` asserts the icon files exist, `icon-96.png` is referenced and
  `favicon.svg` is gone; e2e checks the served HTML links, PNG/ICO magic bytes, and
  `/favicon.svg` → 404.

## M18 — Three cutouts, drawn by dragging (done)

- The tool editor's cutout menu offers three shapes: **Pill** (stadium, 40 x 20 mm),
  **Rounded square** (new `rounded_square` shape, 20 x 20 mm, corner radius 20 % of the short
  side, flat floor) and **Sphere** (the ball dish, r15). Older shapes stay valid in the schema,
  the generator and the overlay, so saved tools keep cutting.
- A press in a cutout mode starts a draw: the drag spans the whole shape (pill end to end —
  length and angle from the drag — rounded square corner to corner, sphere edge to edge) with
  a live preview; the release commits it and the click that follows is ignored; a release
  under 2 mm is a click placing the default size at the press point.
- The ball dish now reaches the resolved cutout depth: centre `depth − radius` below the top,
  capped at `2r − 0.5 mm`, chamfer ring sized to the narrowed rim. A rotated cutout is cut
  with the sign the canvas draws (was mirrored).
- New `patches/tracefinity-cutouts.patch` (applied last), `unit-tracefinity-cutouts`
  (`tests/test_tracefinity_cutouts.py`, 10 passed), `src/lib/cutouts.test.ts` + `ToolEditor`
  drag tests in `unit-tracefinity-frontend`, surface greps the three labels.

## M19 — Cutout parameters, a pixel-sized gizmo, glove-ready defaults (done)

- The cutout selection gizmo is sized in CSS pixels from the measured canvas (`unitsPerPx`,
  ResizeObserver): corner handles 6 px, rotation handle 10 px, stem 16 px, outline rotation
  zones 16 px with 6 px padding — instead of `10 x zvbW / 800` units, which was 30-47 px
  across on a wide window next to a 20 mm pill.
- No draft is drawn on the press: the preview appears from the drag and is the size the
  release places; a press released without a drag places the default at that point.
- A selected cutout has a parameter panel: Length/Thickness, Width/Height, Corner radius
  (`FingerHole.corner_radius`, mm, 20 % default, clamped to half the short side, in the
  schema, `ScaledFingerHole`, cutter and chamfer), Radius, Side, Rotation — Enter commits,
  mirrored under symmetry.
- Glove-ready finger slot default: 24 mm thick x 40 mm long (a 95th-percentile finger ~18.3 mm
  + ~4 mm of glove), parameters to tweak it.
- New `patches/tracefinity-cutout-params.patch` (applied last); backend tests 2 new cases,
  frontend 6 new tests.

## M20 — Cutout rotation snaps to quarter turns (done)

- Dragging a cutout's rotation handle snaps to 0/90/180/270 within 7 degrees (Shift for
  free), using the bin editor's `snapRotationDegrees`; drawing a pill snaps its angle the
  same way (`cutoutFromDrag(..., { snapAngle })`, Shift disables it). Typed rotations are
  exact.
- New `patches/tracefinity-cutout-snap.patch`; tests in `cutouts.test.ts` (4 snapping
  cases) and `ToolEditor.test.tsx` (rotate-handle snap, shift-free).
- `docs/research/tooltrace-ux-notes.md` records the tooltrace designer observations and a
  ranked idea list for the editor.

## M21 — Clearance presets and a finger-notch quick-add (done)

- Bin sidebar: Clearance chips Snug 0.5 / Standard 1.0 / Loose 2.0 / Roomy 3.0 mm under the
  slider, active one highlighted, mm + hint in the title; the slider stays.
- Tool editor: a **Finger notch** toolbar chip drops a default 40 x 24 mm notch at the centre
  of the tool outline, selected so it can be dragged at once; the Cutout menu's Pill entry now
  reads 40x24mm.
- New `patches/tracefinity-editor-chips.patch`; new `BinConfigurator.clearance.test.tsx`
  (2 tests) + a ToolEditor notch test.

## M22 — Per-tool depth card, a depth field that says Default (done)

- `DepthInput` (selected tool, selected hole) shows a `Default` chip while `depth_override` is
  null and a reset-arrow button — `Reset depth to the bin default (<mm> mm)` — once it is
  set, replacing the `×`; the placeholder keeps showing the inherited depth.
- The bin sidebar gains a **Tools** card (`PlacedToolsCard`): every placed tool with its name
  and the same depth control, wired to `placedTools` via `handleToolDepthOverride`.
- New `patches/tracefinity-depth-card.patch`; `PlacedToolsCard.test.tsx` (4 tests) and a
  BinEditorToolbar depth test.

## M23 — Flow strip: Tools › Layout › 3D › Export (done)

- `FlowStrip` above the library strip in the bin editor: each step done (check), current
  (`aria-current="step"`, accent) or pending, from `placedTools.length`, `!!stlUrl`,
  `hasExports`. A reading of the state, not a gate.
- New `patches/tracefinity-flow-strip.patch`; `FlowStrip.test.tsx` (3 states).

## M24 — Undo and redo in the bin editor (done)

- `hooks/useBinHistory.ts`: snapshot stack (MAX_HISTORY 50) with `commit`, `beginDrag`,
  `endDrag`, `undo`, `redo`, `reset`; a drag's many moves become one entry on release.
- The bin page tracks `{ placedTools, textLabels, config }`: placed-tool and text-label
  changes, Add tool, Nest and Optimise commit; the load resets; Undo/Redo buttons beside the
  flow strip; Ctrl+Z / Ctrl+Shift+Z outside inputs.
- New `patches/tracefinity-bin-undo.patch`; `useBinHistory.test.ts` (4 tests).

## M25 — Length-unit preference (mm / in) for readouts (done)

- `lib/units.ts` (`mmToUnit`, `unitToMm`, `formatLength`, `formatSize`, localStorage
  `sporvaerk.units`, `sporvaerk:units` event), `hooks/useLengthUnit.ts`,
  `components/UnitToggle.tsx`.
- The bin sidebar's Dimensions card header carries the `mm | in` toggle; Width, Depth,
  Height and the padding/wall line use `formatLength`, the canvas footer bin size
  `formatSize`. Values, editable fields and the API stay in millimetres.
- New `patches/tracefinity-units.patch`; `units.test.ts` (4) and `UnitToggle.test.tsx` (2).

## M26 — Finger-notch symmetry across the tool, on by default (done)

- `centreAxis` (bbox middle, perpendicular to the longer side) drives notch symmetry unless
  Mirror is on, in which case its axis is used.
- Placement: within 3 mm of the axis → one centred notch; otherwise the notch + its mirror
  twin; Shift on release → single.
- Dragging keeps the twin reflected, creates one for a lone off-axis notch, collapses the
  pair onto the axis; resize, rotate, inspector edits and Delete act on the pair.
- New `patches/tracefinity-notch-symmetry.patch`; tests: centre-axis, pair, centred, Shift,
  draft pair, and the `ToolEditor notch symmetry on move` describe.

## M27 — The pinch notch: 44 x 26 mm straddling the long edge (done)

- `PINCH_NOTCH_LENGTH_MM = 44`, `PINCH_NOTCH_THICKNESS_MM = 26` (thumb 24 + index 18 mm at
  the 95th percentile, plus clearance).
- The Finger notch chip places it straddling the middle of the long edge — top edge for a
  wide/square tool, left edge (rotation 90) for a tall tool — on the symmetry axis, so one
  centred notch; selected and ready to drag. A notch fully inside the outline cuts nothing at
  pocket depth, so it opens the pocket wall instead.
- New `patches/tracefinity-pinch-notch.patch`; chip tests for the wide and tall outlines.
- Not in this stage: the **shared channel** across several aligned tools (a bin-level cutout,
  held for the wrenches photo).

## M28 — Cutouts centred on the tool instead of mirrored (done)

- Supersedes M26's mirror pairs: a new cutout is **one** cutout, its centre aligned to the
  tool's centre line (Shift keeps where it was dropped); dragging moves it alone and magnets
  onto the line within 3 mm; Delete removes only what is selected.
- Mirror (symmetric editing) still mirrors cutouts across its own axis as a pair, as before
  M26; that is the only place a twin is created.
- New `patches/tracefinity-cutout-centering.patch`; test suite reworked for the aligned
  behaviour (21 files / 170 tests).

## M29 — Cutouts are independent bodies in the bin editor (done)

- Press a cutout in the bin view → it is selected and starts its own drag: the move changes
  only that cutout's centre (snapped to the grid when Snap is on), leaving the tool outline
  and every other cutout where they are; no padding clamp.
- The selected cutout's toolbar row keeps the depth field and gains **Remove cutout**
  (deletes only that cutout from its tool).
- New `patches/tracefinity-bin-independent-cutouts.patch`; NEW `BinEditor.holeDrag.test.tsx`
  (drag one cutout alone; remove only the selected cutout).
- Not in this stage: resize/rotate handles for a cutout in the bin view (size stays in the
  tool editor), and the bin-level shared channel (M30).

## M30 — Finger slots respect the wall keep-out and the padding (done)

- `bodyPlacementIsValid` / `clampBodyTranslation` in `lib/padding.ts` (a body of polygons
  checked one at a time) and `cutoutFootprint` in `lib/cutouts.ts` (rotated plan-view polygon).
- Bin editor: dragging a cutout stops at the wall margin and the padding gap to other tools
  (never its own outline); dragging a tool clamps `[outline, ...cutout footprints]`.
- New `patches/tracefinity-cutout-limits.patch`; 4 new tests in `BinEditor.holeDrag.test.tsx`
  (wall stop 28.6, gap stop 73, own tool not a limit, tool drag stopped by its cutout).

## M31 — Cutout resize and rotate handles in the bin editor (done)

- A selected cutout in the bin view shows its handles: 4 corner grips + rotate handle on a
  stem for the rectangular family; one edge grip (+ a rotate handle on a square) for round
  shapes; sized from the bin's `handleR` / `handleOffset`.
- Corner drags pin the opposite corner (`resizeRectCutout`); the rotate handle uses the same
  7 degree quarter-turn magnet as the tool editor (Shift frees it).
- Limits: a resize is scaled back toward its starting size at the wall keep-out / another
  tool's padding (10-step search); a turn that would cross a limit is not applied.
- New `patches/tracefinity-bin-cutout-handles.patch`; NEW `BinEditor.cutoutHandles.test.tsx`
  (4 tests).

## M32 — Finger channels: bin-level slots across several tools (done)

- `BinModel.channels` / `GenerateRequest.channels` / `BinUpdateRequest.channels`; the bin
  update stores them, `_generate_bin_stl` hashes and passes them, and the generator cuts
  them with `_make_finger_channels` (synthetic carrier polygon through `_make_finger_holes`,
  cutout depth or per-channel `depth_override`).
- Bin editor: **Channel** button adds a 60 × 26 mm pill at the bin centre; channels are
  drawn by `CutoutOverlay` in bin space, selected/dragged (clamped by the wall margin and
  every tool's padding gap), resized/rotated with the cutout handles, depth-overridable and
  removable on their own; saved with the bin and tracked by undo/redo.
- New `patches/tracefinity-finger-channels.patch`; NEW `BinEditor.channels.test.tsx` (3
  tests); NEW `tests/test_tracefinity_channels.py` (5 tests, in `unit-tracefinity-cutouts`).
- Deferred: channels in the foam/DXF exports, channel chamfers; the auto-placement idea
  (one channel found at a shared offset across a row) still awaits the wrenches photo.

## M33 — A channel crosses the pockets it joins (done)

- The wrenches reference makes the shared channel one slot over the pocket ends, so a channel
  is now held only by the bin wall margin: `othersFor(CHANNELS_ID) === []` in the drag,
  resize and rotate clamps. Per-tool cutouts keep the 5 mm padding gap to other tools.
- The join needs no new geometry: pocket and channel cutters share `wall_top_z` and
  `cutout_depth`, so their union is one opening of one depth (new backend join test).
- `patches/tracefinity-finger-channels.patch` regenerated; +1 frontend test (4 in
  `BinEditor.channels.test.tsx`), +1 backend test (6 in `test_tracefinity_channels.py`).

## M34 — A channel's top edge is chamfered like the pockets (done)

- `_channel_carrier(config)` extracted; the chamfer pass hands the carrier to
  `_make_finger_hole_chamfers`, so `cutout_chamfer > 0` eases the channel's top edge and
  clamps it to the channel's own depth - 1 mm. The foam/DXF leftover is closed as moot:
  Tracefinity has no DXF/foam export (the foam flow is the planner's `outline2tray` ->
  `tray2foam`, which never sees a bin or a channel).
- `patches/tracefinity-finger-channels.patch` regenerated; +3 backend tests
  (`test_tracefinity_channels.py` now 21).

## M35 — Point-to-point reference: scale a photo without paper (done)

- `POST /api/sessions/{id}/reference` {p1, p2, length_mm} -> `scale_factor = length_mm / |p1 -
  p2|` (min 5 px), corrected image = the upload (no warp), original kept; `Session.scale_mode`
  and `scale_reference` record the choice; corners sets `scale_mode = paper` and clears it.
- Corners step: **Scale from: Paper corners | Measure**; Measure draws two draggable handles
  (`ReferenceScaleEditor`), takes the length in mm, shows `px = mm` and posts the pair;
  `afterScale()` is shared with the paper path (one tracer traces at once).
- `patches/tracefinity-reference-scale.patch` registered in `nix/tracefinity.nix`; tests:
  7 backend (`test_tracefinity_reference.py`), 7 `reference.test.ts`, 3 trace page tests (the
  page test now runs in the gate), and the e2e reference session.

## M36 — Thickness from a side profile photo (done)

- `services/thickness.py`: `round_up_tenth`, `thickness_mm`, `profile_extremes` (convex hull
  -> minimum-area rectangle -> the top of the thickest column and the base edge under it).
- `Session.kind` (`top` | `side`); `POST /upload?kind=side`; `GET /api/sessions/{id}/thickness-extremes`;
  `POST /api/tools/{id}/thickness` -> `Tool.thickness_mm` + `thickness_measurement`; side
  sessions are skipped by `GET /api/sessions`; `ToolSummary.thickness_mm`.
- Tool page **Side profile** card + `ThicknessDialog` (photo -> reference pair, length
  prefilled from the outline -> trace + extremes -> two draggable handles -> save);
  `lib/thickness.ts`; `patches/tracefinity-side-thickness.patch`.
- Tests: 12 backend (`test_tracefinity_thickness.py`, cutouts check now 39), 4
  `thickness.test.ts` + 2 `ThicknessDialog.test.tsx` (frontend 28 files / 220), and the e2e
  side-profile scenario (a generated 10 px/mm fixture, 9.5 mm head).

## M37 — A pocket's default depth is the tool's measured thickness (done)

- Depth order `depth_override -> thickness_mm -> cutout_depth`, resolved by
  `effective_depth_override` into `ScaledPolygon.depth_override` (5 mm floor, max depth
  unchanged). `PlacedTool.thickness_mm` synced in `sync_placed_tools` and copied by
  `_build_bin_from_tools`; it rides the STL cache hash.
- Bin editor: `toolDepth` mirrors the resolver; the tool depth shows **Measured 9.5 mm** and
  the matching placeholder; cutouts inherit their holder tool's default
  (`selectedHoleToolDepth`); the cutout overlay's default depth follows the thickness.
- `patches/tracefinity-thickness-depth.patch`; tests: 42 backend, 28 files / 223 frontend.

## M38 — sporvaerk core: one handle editor, one depth rule, one outline (done)

- Frontend: `lib/imageEditor.ts` (pure fit / client->image / zoom-pan / zoom clamp / default
  frames), `components/ImageHandleEditor.tsx` (the one handle editor; `PaperCornerEditor` 388 ->
  31 lines, `ReferenceScaleEditor` 373 -> 47), `lib/pocketDepth.ts` (`clampPocketDepth`,
  `resolvePocketDepth`; the 19 inline `min(maxDepth, max(5, ...))` clamps are gone; `toolDepth`
  moved out of `lib/thickness.ts`), `clampTranslation` delegates to `clampBodyTranslation`.
- Backend: `_hole_outline_cs(fh)` is the one outline for square / rectangle / filleted
  rectangle / stadium / rounded square; the generator's cutter (stadium, rounded square) and
  the chamfer both build from it; circle and cylinder have none.
- Tests: frontend 30 files / 231 (+7 `imageEditor.test.ts`, +2 `pocketDepth.test.ts`, -1 moved
  `toolDepth`), backend 45 (+3 `test_tracefinity_core.py`); geometry tests unchanged.

## M39 — text labels rotate like everything else; finger channels stay inside the bin (done)

- Shared rotation: `dragTargetDegrees` / `dragRotation` / `rotationReadoutAnchor` in
  `lib/rotation.ts`; the tool, cutout and text-label rotate handles all call them (the label
  had a free-spinning handle: no magnet, no Shift, no readout); the badge is `{ x, y, angle }`
  in mm so any of the three can show it; `lib/labels.ts` `labelHitBox` is the one label box
  (canvas hit rect, selection frame, badge anchor); `RotationControl` in `BinEditorToolbar`
  (readout + 90 degree steps) serves the selected tool and the selected label.
- Channel limits: `clampDeltaToWall` in `lib/padding.ts` keeps a cutout inside the wall
  keep-out even when its start is invalid (a sticking-out channel dragged back in, never
  through); a sticking-out cutout does not grow when resized; `layoutExtentMm` puts the
  channels into the auto-size grid; backend `_clip_cutter_to_interior` clips the channel cutter
  and its chamfer to the interior prism; channels (and their chamfer) are cut outside
  `if polygons:`, so a bin with no tools gets them too.
- Tests: frontend 32 files / 245 (+2 `rotation.test.ts`, +3 `labels.test.ts`, +2
  `padding.test.ts`, +1 `cutouts.test.ts`, +1 toolbar rotation, +3 `BinEditor.rotation.test.tsx`,
  +2 channels); backend 47 (+1 clipped cutter extents, +1 generated bin removal = clipped area
  x depth).

## M40 — text labels drag freely after a layout; nest and optimise keep finger channels inside the wall keep-out (done)

- Label drag: `BinEditor.tsx` drops the same-zone guard (`wasInCutout !== nowInCutout -> return`)
  and its `isInsideCutout` / `pointInRing` helpers; a label follows the pointer across tool
  outlines in either direction and the generator resolves its height from the anchor's zone
  (pocket floor inside a cutout, bin surface otherwise). The guard trapped a label that
  **Optimise layout** had left over a tool outline.
- Channel keep-out after a layout: backend `services/nesting.py` gains `channel_half_extents`
  (rotated box for the rectangular family, radius for a circle — the backend twin of
  `cutoutFootprint`) and `clamp_channels_to_wall` (footprint keeps `inset + clearance + padding`
  from every wall, a channel wider than the keep-out is centred); `_layout_bin` (nest and
  optimise) clamps the bin's channels into the wall keep-out of the grid it chose.
- Tests: frontend 33 files / 247 (+1 file, +2 `BinEditor.labels.test.tsx`); backend nesting 26
  (+5); `tests/e2e-tracefinity.py` nest/optimise channel checks.

## M41 — the measure pair snaps to the tool's outer edge (done)

- `lib/toolOutline.ts` (new): the tool's rim in the photo is the edge of what a border flood fill
  (24 RGB step, seeded only from border pixels within 48 RGB of the border's median colour) leaves
  behind; regions under 25 % of the largest are specks, a foreground over 60 % of the frame is a
  sheet and returns nothing. `nearestOutlinePoint` (snap, 14 screen px) and `outlinePath` (dotted
  silhouette); `loadToolOutline` reads the photo through a canvas downscaled to 1400 px.
- `ImageHandleEditor` gains an optional `snapToToolOutline`: it draws the dotted rim and a
  dragged handle snaps onto the nearest rim point, converting the 14 px radius through
  `displayScale * zoom` so the feel is the same at every zoom. `ReferenceScaleEditor` opts in, so
  the trace Measure step and both thickness-dialog steps snap; the paper corner frame does not.
- Tests: frontend 35 files / 262 (+8 `lib/toolOutline.test.ts`, +2
  `components/ReferenceScaleEditor.test.tsx`); patch `tracefinity-measure-snap-outline.patch`.

## M42 — measure handles snap to the tool's tip and back, and Shift constrains to 45° (done)

- `lib/toolOutline.ts`: `toolExtremes` — the tip and back are the two ends of the long axis of
  the rim's minimum-area bounding rectangle (3° candidate rotations over the convex hull), each
  the mean of the rim points within 2 % of the axis extreme (at least 1 px), the extreme kept
  exactly so the span is the tool's length; `constrainAngle` — Shift snaps the drag vector to
  the nearest 45° ray, its length the projection; `nearestExtreme`; `EXTREME_SNAP_RADIUS_PX = 24`
  (screen px) beside the rim's 14.
- `ImageHandleEditor`: CAD precedence — tip/back within 24 px, then Shift, then the rim within
  14 px, then the pointer; Shift pressed/released mid-drag re-evaluates the last pointer; the
  tip and back draw as yellow circle-and-tick markers.
- Tests: frontend 35 files / 272 (+7 `lib/toolOutline.test.ts`, +2 `ReferenceScaleEditor.test.tsx`).

## M43 — the measure pair sits on one straight axis line, and the dotted rim is gone (done)

- `lib/toolOutline.ts`: `toolExtremes` now returns both ends on the axis centre line — the middle
  of the rim's extent across the long axis, at each axis extreme — so the tip and back are one
  straight line and the span is the tool's length. The M42 band mean averaged rim points at
  different heights (119.8 px apart on the user's own photo, where the handle end is 60 px tall
  and the jaw end 10 px), which tilted the measured span. `outlinePath` removed: the rim is a
  snap target, not a drawing.
- `ImageHandleEditor`: one straight dashed axis guide from the back to the tip
  (`data-testid="tool-axis"`) plus crosshair markers (`tool-tip`, `tool-back`) — no dotted rim.
- Tests: frontend 35 files / 272 (the unbalanced-rim collinearity test pins both ends to y = 30;
  the editor test pins the guide's endpoints).

## M44 — a cutout stays selected after the press that placed it (done)

- `BinEditor.tsx`: a pointer gesture ends with a `click` the browser dispatches on the canvas
  (common ancestor of press and release); `handleBackgroundClick` now consumes that one click
  (`gestureClickRef`, armed on `mouseup`, re-armed by every captured `mousedown`) instead of
  clearing the selection the press just made. A clean click on the empty canvas still deselects.
  Without it a selected cutout lost its resize grips and rotate handle immediately.
- Tests: frontend 36 files / 276, incl. new `BinEditor.cutoutClick.test.tsx` (4 tests: press
  keeps the handles, drag keeps them, background click deselects, background press with no
  cutout pressed deselects). Red proof: the 4 fail on the unpatched `BinEditor.tsx`.
- New patch `tracefinity-cutout-click-selection.patch`, last in the chain.

## M45 — a channel edit regenerates the bin (done)

- `app/bins/[id]/page.tsx`: `channels` joins `generationKey` (and its memo deps) and the 1 s
  regenerate effect's deps. The channel was saved and counted towards auto-size, but a
  channel edit never fired `generateBinStl` — the preview and export stayed on the previous
  STL until an unrelated edit changed the key.
- Tests: frontend 37 files / 280, new `app/bins/[id]/page.channels.test.tsx` (3: add, drag,
  remove the last channel each regenerate). Red proof: the 3 fail on the unpatched page.
- New patch `tracefinity-channel-regenerate.patch`, last in the chain.

## M46 — the bag of tools now has a card per tool (done)

- `lib/placedTools.ts`: `duplicatePlacedTool` (a copy beside the source at the padding gap,
  scanning right/below/left/above in 1 mm steps until `bodyPlacementIsValid` holds),
  `newPlacedToolId`.
- `PlacedToolsCard.tsx`: a thumbnail of the placed outline per row, Duplicate and Delete
  buttons, and `resolvePocketDepth` + `defaultLabel` so a measured tool reads
  "Measured 9.5 mm" there too (it read "Default").
- `app/bins/[id]/page.tsx`: `handleDuplicateTool` / `handleDeleteTool` through
  `handlePlacedToolsChange` (history, save, regenerate follow).
- Tests: frontend 38 files / 289 — `lib/placedTools.test.ts` (5), `PlacedToolsCard.test.tsx`
  +3, `app/bins/[id]/page.test.tsx` +2.
- New patch `tracefinity-per-tool-card.patch`, last in the chain.

## M47 — the bin editor can type a cutout's parameters (done)

- `components/CutoutParamFields.tsx` (new): the cutout parameter fields, lifted out of
  `ToolEditor.tsx` so both editors render the one component (its local `HoleField` removed).
- `lib/cutouts.ts`: `resizeCutoutTyped` (floors at 1 mm, keeps the centre and the rectangular
  radius as the bounding half-size), `lerpCutout`, `fitCutoutWithin` — the growth-limit
  bisection the resize drag did inline, now shared by the grips and the typed fields.
- `BinEditor.tsx`: a `cutout-params` panel at the right edge when a cutout or channel is
  selected; `updateSelectedHole` clamps a typed patch to the wall keep-out / padding exactly
  as the drag does.
- Tests: frontend 39 files / 299 — `lib/cutouts.test.ts` +7, `BinEditor.cutoutParams.test.tsx` (3).
  `tsc --noEmit` rc=0 (it caught a nullable `corner_radius` vitest did not).
- New patch `tracefinity-cutout-params-bin.patch`, last in the chain.

## M48 — keyboard shortcuts, indicated on the buttons (done)

- `lib/shortcuts.ts` (new): `BIN_SHORTCUTS` (the one table: V select, T text, C channel,
  G snap, Del/Backspace delete selection, R / Shift+R rotate ±90°, Ctrl+Cmd+D duplicate,
  Esc deselect, `?` list, Ctrl+Z / Ctrl+Shift+Z listed for the page), `matchShortcut`,
  `shortcutLabel`, `isTypingTarget`.
- `components/ShortcutsDialog.tsx` (new): the `?` list, grouped Tools / Edit / View.
- `BinEditor.tsx`: one window listener; each key runs the same handler as its button
  (`handleDelete*`, `handleRotateToolBy`, `handleAddChannel`, page `onDuplicateTool`).
- `BinEditorToolbar.tsx`: kbd chip on Select/Text/Channel/Snap, `aria-keyshortcuts`, title
  `· <key>`, a Keyboard button; `page.tsx` passes `onDuplicateTool={handleDuplicateTool}`.
- Tests: frontend 41 files / 317 — `lib/shortcuts.test.ts` (7), `BinEditor.shortcuts.test.tsx` (11).
- New patch `tracefinity-keyboard-shortcuts.patch`, last in the chain.

## M49 — the tool editor gets its keys; undo/redo answer Ctrl+Y (done)

- `lib/shortcuts.ts`: `TOOL_SHORTCUTS` + `matchToolShortcut` (V select, A add point, X
  remove point, P/Q/O cutout shapes, N finger notch, F fill in, R / Shift+R rotate ±90°,
  G snap, Del/Backspace delete cutout, Esc deselect, `?` list; undo/redo owned by
  `useHistory`). `shortcutLabel` reads both tables; the bin Redo entry lists Ctrl+Y.
- `components/Kbd.tsx` (new, shared by both toolbars); `ShortcutsDialog` takes a table
  (defaults to the bin list) and derives its groups from it.
- `ToolEditor.tsx`: one listener, same handlers as the buttons, refuses disabled modes;
  `ToolEditorToolbar.tsx`: kbd chips, `aria-keyshortcuts`, `aria-pressed`, title `· <key>`,
  Keyboard button.
- `hooks/useHistory.ts`: Ctrl+Z/Ctrl+Shift+Z/Ctrl+Y with the `isTypingTarget` guard (the
  latent bug: Ctrl+Z inside a Size field undid the outline); the bin page answers Ctrl+Y too.
- Tests: frontend 43 files / 333 — `ToolEditor.shortcuts.test.tsx` (9), `lib/shortcuts.test.ts` +4,
  `hooks/__tests__/useHistory.test.ts` +2.
- New patch `tracefinity-tool-editor-shortcuts.patch`, last in the chain.

## M50 — the tool editor page's floating panels stack in columns (done)

- `app/tools/[id]/page.tsx`: the cards move from fixed absolute offsets into two flex
  columns — `editor-left-column` (breadcrumb + Projects), `editor-right-column` (Side
  profile + a slot div passed down as `panelHost`).
- `components/ToolEditor.tsx`: optional `rightPanelHost` — the selected cutout's parameter
  panel is portaled into that slot (falling back to the anchored position without a host);
  the toolbar band reserves the right column (`right-[268px]`).
- Tests: frontend 44 files / 337 — `app/tools/[id]/page.test.tsx` +2 (columns; panel portaled after
  Side profile). The page test joins the vitest list (the gate did not run it before).
- New patch `tracefinity-panel-column.patch`, last in the chain.

## M51 — the arrow keys nudge the selection (done)

- `lib/nudge.ts` (new): `clampNudge` — the drag's translation rule as a pure function (valid
  starts bisect to the wall keep-out / padding gap; a cutout that already sticks out is
  pulled back to the wall, a tool that breaks the padding moves freely). The tool-drag and
  cutout-drag clamps in `BinEditor` now call it: one implementation for drag and nudge.
- `BinEditor.nudgeSelection`: arrows move the selected tool (cutouts and rings with it),
  the selected cutout (channels too) or the selected label 1 mm, Shift 10 mm; each nudge is
  one history entry; nothing selected → nothing.
- `lib/shortcuts.ts`: nudge-left/right/up/down rows, arrow matching before the Shift check,
  `nudgeStep(e)`; the `?` list shows both steps.
- Tests: frontend 46 files / 353 — `lib/nudge.test.ts` (5), `BinEditor.nudge.test.tsx` (7),
  `lib/shortcuts.test.ts` +4.
- New patch `tracefinity-arrow-nudge.patch`, last in the chain.

## M52 — flip / auto-orient keys, finger notch discovery, printable preset (done)

- `lib/shortcuts.ts`: `flip-horizontal` (Shift+H), `flip-vertical` (Shift+V),
  `auto-orient` (Shift+A) in the tool table; Shift branch maps r/h/v/a.
- `ToolEditor.tsx`: the three keys call `flipAll` / `handleAutoRotateWrapped` (same
  handlers as the buttons; auto-orient refuses when there is no page handler or one is
  running). `ToolEditorToolbar.tsx`: aria-keyshortcuts + titles on flip/auto; cutout menu
  gains a Finger notch entry and the "anywhere on the tool" note.
- `CutoutParamFields.tsx`: Printable notch · 40 × 24 mm preset for pills (shared by both
  panels).
- Tests: frontend 46 files / 360 — `lib/shortcuts.test.ts` +2, `ToolEditor.shortcuts.test.tsx` +4,
  `ToolEditor.test.tsx` menu test, `BinEditor.cutoutParams.test.tsx` +1.
- New patch `tracefinity-tool-editor-flip-keys.patch`, last in the chain.

## M53 — the bin page: a wider collapsible sidebar, a next-step hint, screen-driven layout (done)

- `bins/[id]/page.tsx`: sidebar 280 px expanded, 36 px rail collapsed (PanelLeft button,
  `aria-expanded`, persisted in `sporvaerk:bin-sidebar`); `100dvh`; canvas and 3D preview
  stack on a narrow screen (`flex-col lg:flex-row`); 3D empty states name the next action.
- `FlowStrip.tsx`: `nextAction(...)` beside the steps as `Next: …` (testid `flow-next`).
- Tests: frontend 46 files / 366 — `FlowStrip.test.tsx` +3, `bins/[id]/page.test.tsx` +3.
- New patch `tracefinity-bin-sidebar-flow.patch`, last in the chain.

## M54 — "?" help everywhere it matters, and widths that follow the window (done)

- `components/HelpTip.tsx` (new, shared): a focusable "?" button named "About <option>" with
  its explanation in a tooltip on hover and focus. BinConfigurator's private tip (an `i`
  span) is gone; toggles are `role="switch"` with `aria-checked`.
- "?" added to the bin page's Width/Depth/Height/Padding rows (Padding's raw `title`
  replaced), the 3D preview header, and the flow strip.
- `globals.css`: `--tool-left-col`, `--tool-right-col`, `--bin-sidebar-w` (`clamp()`); the
  tool page columns, the editor's toolbar band and the bin sidebar read them. `100dvh` on
  the tool and trace pages.
- Tests: frontend 47 files / 372 — `HelpTip.test.tsx` (2), `FlowStrip.test.tsx` +1,
  `bins/[id]/page.test.tsx` +1, `tools/[id]/page.test.tsx` +1,
  `ToolEditor.shortcuts.test.tsx` +1, `BinConfigurator.depth.test.tsx` switch query.
- New patch `tracefinity-help-tips-fluid-layout.patch`, last in the chain.

## M55 — recommended cutout sizes, named with the hand they fit; a first-run coach (done)

- `lib/recommendedCutouts.ts` (new): one table for pill / pinch notch / channel / sphere /
  rounded square — size from the `lib/cutouts` constants, the hand it fits, and the basis.
  `lib/cutouts.ts` gains `SPHERE_RADIUS_MM`, `ROUNDED_SQUARE_MM`; the tool editor's click
  defaults read them.
- `components/CutoutCoach.tsx` (new) + `ToolEditor`: a tool with no cutout shows "Start with
  a finger notch — 44 × 26 mm, fits a bare hand or a work glove", `?` for the basis, **Add
  the recommended notch** / **Not now**, remembered in `sporvaerk:cutout-coach-dismissed`.
- `ToolEditorToolbar`: the cutout menu shows the recommended sizes with bases in the titles
  and a note that they are defaults, not limits. `CutoutParamFields`: **Use recommended ·
  <size>** + "Fits …" + `?` for the selected shape (channel gets its own in the bin editor).
- Tests: frontend 50 files / 386 — `recommendedCutouts.test.ts` (4), `CutoutCoach.test.tsx` (4),
  `ToolEditor.coach.test.tsx` (4), `BinEditor.cutoutParams.test.tsx` +2, `ToolEditor.test.tsx` +2 assertions.
- New patch `tracefinity-recommended-cutouts.patch`, last in the chain.

## M56 — the recommended sizes say they are based on the median adult hand (done)

- `lib/recommendedCutouts.ts`: the pill, pinch notch, channel and sphere `basis` strings
  now start from the median adult hand (50th percentile: index 15.2, middle 15.4, thumb
  16.4 mm) and still note that a 95th-percentile finger with a glove clears; the rounded
  square keeps "no hand rule". `lib/cutouts.ts` provenance comments follow.
- docs: the recommended-sizes table and the two older cutout paragraphs quote the median
  column; the stale "Printable notch" label reads "Use recommended". `DECISIONS.md` gains a
  row beside the M19 one.
- Tests: frontend 50 files / 386 (no new tests) — `recommendedCutouts.test.ts` median assertions,
  `CutoutCoach.test.tsx` tooltip names the median thumb (no new files).
- New patch `tracefinity-median-hand-basis.patch`, last in the chain.

## M57 — the photo keeps its pixels on the way in; choose another photo from a session (done)

- backend `image_ingest.py`: `JPEG_REENCODE_QUALITY = 95`, `JPEG_REENCODE_SUBSAMPLING = 0`
  (4:4:4) replace `quality=90`; an upload that needs no change is still returned
  byte-for-byte.
- backend `image_processor.py`: the corner-corrected photo is written as PNG (lossless) for
  every upload type, not at the upload's own suffix.
- backend `constants.py`: `MAX_UPLOAD_DIM = 4096` (was 2048, lived in `routes.py`); a 12 MP
  phone photo (4032 px) is no longer downscaled on ingest or in the warp. The mask model
  still reads at most `MAX_MASK_DIM` (2048 px).
- frontend `app/trace/[id]/page.tsx`: **Choose another photo** in the sidebar at every step —
  uploads the picked file, carries the station and `loop` query, opens the new session; a
  session that already has outlines asks first (ConfirmModal, **Replace photo** / **Keep
  this photo**).
- tests: backend `tests/test_tracefinity_photo_fidelity.py` (6) in a new check
  `unit-tracefinity-photo-fidelity`; frontend `page.test.tsx` +4 (a new
  `trace editor choose another photo` block), `lib/api.test.ts` +1 (the File arrives
  untouched), `src/lib/api.test.ts` added to the nix vitest list.
- New patch `tracefinity-photo-fidelity.patch`, last in the chain.

## M58 — the cutout depth sits with the cutout's other typed fields (done)

- `frontend/src/components/CutoutParamFields.tsx`: an optional `depth` prop renders the same
  `DepthInput` the toolbar used inside the panel's 2-column grid, under the typed sizes, with a
  `?` (HelpTip) naming the inherited default and the maximum.
- `frontend/src/components/BinEditor.tsx`: passes `depth` for a selected tool cutout only —
  `depth_override`, the inherited default (tool override, else measured thickness, else the
  bin's cutout depth), `maxCutoutDepth` and `setHoleDepthOverride`; the tool editor's
  `CutoutParamFields` passes nothing.
- `frontend/src/components/BinEditorToolbar.tsx`: the cutout block's depth row and its
  `selectedHoleToolDepth` / `onSetHoleDepthOverride` props are gone; the shape summary and
  **Remove cutout** stay.
- tests: `BinEditor.cutoutParams.test.tsx` +5 (depth shown with placeholder + Default chip,
  typed override, max clamp, measured thickness as default, reset), `BinEditorToolbar.depth.test.tsx`
  updated (no spinbutton for a hole), `BinEditorToolbar.rotation.test.tsx` prop dropped.
- New patch `tracefinity-cutout-depth-panel.patch`, last in the chain.

## M59 — a tool's finger holes are part of its keep-out in the layout (done)

- `backend/app/services/nesting.py`: `finger_hole_footprint` mirrors the editor's
  `cutoutFootprint` (24-gon for a circle, the rotated width x height box for the rectangular
  family); `_shape_of` = pocket ∪ outline⊕clearance ∪ every hole footprint⊕clearance, in the
  pocket's currency (a hole keeps `inset + padding` from the wall and `padding` from another
  tool's pocket = the editor's `inset + clearance + padding` and `2*clearance + padding`).
  Nest, optimise, `_pocket_bounds` (grid span and centring) and `layout_violations` use it.
- `backend/app/api/routes.py`: `_build_bin_from_tools` sizes a new bin from the outlines and
  their cutout footprints.
- `frontend/src/lib/cutouts.ts`: `layoutExtentMm` reaches over each placed tool's finger holes
  (auto-size); `frontend/src/lib/padding.ts`: `paddingViolations` measures a tool body (outline
  + cutout footprints) against the wall and the other tools; `app/bins/[id]/page.tsx`:
  `handleAddTool` sizes and centres by the body.
- Live effect: the `test` bin (2101G + tool 1, padding 0) now optimises to 5x3 (15 cells) with
  the dishes inside the keep-out, instead of 7x2 (14 cells) with two dishes through the wall.
- tests: `tests/test_tracefinity_nesting.py` +3 (red proved: dish at 82 in an 84 mm grid, grid
  2 units, gap 0.0 mm); `lib/padding.test.ts` +1, `lib/cutouts.test.ts` +1; e2e keeps the
  fixture tool's stadium slot inside the wall keep-out after nest and optimise.
- New patch `tracefinity-cutouts-in-the-packer.patch`, last in the chain.

## M60 — serve the UI on the LAN, behind a login (done)

- `nix/tracefinity-launcher.sh`: `--host ADDR` (IPv4 literal, default `127.0.0.1`); nginx
  `listen ${HOST}:${PORT}`; the serving line names the address when it is not loopback; uvicorn
  and the Next server stay on `127.0.0.1` — nginx is the only listener that can face the network.
- `nix/tracefinity-module.nix`: `host` (default `127.0.0.1`) and `authSetupEnabled` (default
  true → `AUTH_SETUP_ENABLED`); `ExecStart` passes `--host`; assertions refuse `host` beyond
  loopback while `authMode` is `open` or `authSetupEnabled` is true.
- tests: `unit-nixos-module` asserts the default `--host 127.0.0.1`, the `0.0.0.0` + native +
  setup-closed unit, and both refusals (and that loopback open is not refused);
  `tracefinity-surface` checks `--host` in the help and five bad values refused; `e2e.sh` boots
  twice — default `nginx.conf` loopback-only, `--host 0.0.0.0` writes `listen 0.0.0.0:PORT`,
  `/health` answers, no child survives.
- docs: "Reach the UI from another device" (firewall rule scoped to `LocalSubnet`, the guards,
  the plain-HTTP camera caveat).

## M61 - the phone's own camera app takes the photo (done)

- `frontend/src/lib/camera.ts` (new): `canOpenLiveCamera()` (secure context **and**
  `getUserMedia`; a phone on `http://<lan>:3000` has neither), `isTouchPointer()`
  (`(pointer: coarse)`), `prefersCameraApp()` = a finger pointer with no live camera.
- `frontend/src/components/CameraInput.tsx` (new): the hidden file input carrying
  `accept="image/*"` and `capture="environment"` behind a button; the shot is handed over and
  the field cleared, so the same photo can be taken again. `hooks/useCameraApp.ts` (new) is
  the effect-settled boolean the pages render from (matchMedia/getUserMedia are browser facts).
- `ImageUploader`: on such a device **Take photo** (camera app) sits beside **Upload photo**
  (library); a desktop, or a browser with a live camera, keeps the old actions.
- `app/trace/page.tsx`: skips `startCamera()` when the browser has no `getUserMedia`, hides
  **Start camera**, and puts **Take photo** in the sidebar and the bottom bar (also for the
  loop flow's **Skip to Save**); the note says a camera-app photo keeps its EXIF, so the
  camera distance check runs.
- tests: `src/lib/camera.test.ts` (6), `src/components/CameraInput.test.tsx` (4),
  `ImageUploader.test.tsx` +2 (5), `app/trace/page.test.tsx` +3 (35); all four files in the
  `unit-tracefinity-frontend` list - 51 files / 401 -> 55 files / 451. Red before the change:
  5 failed across the three files that existed.
- `tracefinity-surface` greps `capture:"environment"` and `No live preview` in the bundle.
- New patch `tracefinity-phone-camera.patch`, last in the chain.

## M62 - a photo whose paper was not found says so (done)

- Measured on the owner's phone upload (`4032x2268`, session `126e725b`): the sheet's bottom
  edge sits 38 px from the frame; the detector's frame-edge guard rejects any candidate whose
  box comes within 2 % of the border (45 px; 90 px in the bright-region path), so
  `detect_paper_corners` returned `None`, `corner_source` was `none`, and the editor silently
  painted the assumed 10 % inset quad as a detection - 740 px off on the right edge. Padding
  the same file 5 % detects it correctly.
- `lib/constants.ts`: the copy lives once - `PAPER_NOT_FOUND_TITLE`, `PAPER_NOT_FOUND_BODY`,
  `SHEET_GAP_HINT`.
- `app/trace/[id]/page.tsx`: on the corners step in the paper scale mode a session with no
  `detected_corners` and no station shows a warning notice that the four handles are a guess;
  detected or station corners stay silent; `redetectCorners` now records `detected_corners` on
  the session so a successful redetect drops the notice; the measure mode never shows it.
- `app/trace/page.tsx` and `components/ImageUploader.tsx`: `SHEET_GAP_HINT` where the phone
  camera app is offered (a live camera shows neither).
- tests: `app/trace/[id]/page.test.tsx` +5 (36), `app/trace/page.test.tsx` +1 (36),
  `ImageUploader.test.tsx` +1 (6). Red before the change: 4 failed across 3 files.
- `tracefinity-surface` greps `find the paper in this photo` and
  `small gap of table around the sheet`.
- New patch `tracefinity-paper-not-found-notice.patch`, last in the chain.
- Not a detector change: relaxing the guard measured 40-50 px corner error (2 % scale) on
  this file versus <=8 px for all five fixture photos - reworking the closing kernel is its
  own change.

## M63 - the pocket depth follows the tool's thickness along an axis (done)

- Measured on the live side traces: Bahco 4130 Flush Cutter (13.0 mm) varies 4.0-17.4 mm along
  its length; Bahco 2101G-160 (20.0 mm) varies 5.5-20.0 mm; a uniform pocket is up to 14.5 mm
  too deep at the thin station. A screwdriver handle is 33 mm, its bit holder 13 mm.
- `app/services/thickness.py`: `silhouette_axis` / `tool_axis` (the outline's minimum-area
  rectangle long side - a default only), `silhouette_stations` (equal bands along any axis,
  perpendicular span per band, slabs inset 2 % so a wall is not measured as thickness),
  `profile_stations` (laid onto the tool by fraction of extent, `flip`, `t_max` clamp),
  `quantise_depth_up`, `depth_bands` / `merge_bands` (`depth(u) = (t_max + t(u)) / 2`, rounded
  up to the step), `generation_profile` (axis turned by the placement rotation, stations as
  fractions).
- `schemas.py`: `ThicknessStation`, `DepthBand`, `ThicknessProfile{axis_deg, stations,
  step_mm, bands}`, `ThicknessProfileRequest`; `Tool` and `PlacedTool` carry the profile.
- `routes.py`: `POST /tools/{id}/thickness-profile` (fills `bands` at save), the generator
  profile in `_generate_bin_stl`, profiles in `input_hash`; `polygon_scaler` and `bin_service`
  carry and sync it.
- `stl_generator_manifold.py`: `_profile_bands` + `_banded_polygon_cutters` - one prism per
  depth band (`CrossSection.batch_boolean(Intersect)` with a slab, extrude at
  `wall_top_z - depth`, `batch_boolean(Add)`), chamfer clamped to the shallowest band, flat
  fallback when there is no profile or every band equals the flat depth. `STL_GEOMETRY_VERSION`
  2 -> 3.
- Frontend: `lib/depthProfile.ts` (`depthAt`, `quantiseDepthUp`, `profileLevels`,
  `outlineAxisDeg`, `profileAxisLabel`), `ThicknessDialog` axis/step/flip controls, the Side
  profile card's `tool-depth-profile` readout, `setToolThicknessProfile` in `lib/api.ts`.
- tests: `tests/test_tracefinity_depth_profile.py` 27 passed (5 of 5 cutter tests fail with the
  banding stubbed out), existing cutouts/thickness/channels 37 passed, frontend 20 passed
  across `depthProfile`, `ThicknessDialog`, `tools/[id]/page`, `pocketDepth`; `tsc` 0.
- `tracefinity-surface` greps `depth-profile` and `Profile axis`; new patch
  `tracefinity-depth-profile.patch`, last in the chain.
- Not in this milestone: the foam path (`outline2foam` / `tray2foam` still read the tool SVG
  and a flat `tool_depth_mm`), depth zones drawn for a tool with no side photo, a revolved
  cradle.

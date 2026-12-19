# Decisions

Locked choices and their reasons. A locked choice changes only by a new dated row, keeping
the old one struck through, so the rejected reason stays on the record.

## Locked

| # | Decision | Why |
| --- | --- | --- |
| D1 | The ecosystem is its own flake, `toolgrid`, at `~/projects/toolgrid`; `flake-parts`, `systems = [ "x86_64-linux" ]`; phoenix consumes it later as a pinned input (`?ref=`), not in M1. | The owner asked for a flake of its own; a standalone flake keeps the gate small and the phoenix pin explicit. (Name defaulted after the question timed out; renaming now is a directory rename.) |
| D2 | Reuse over rebuild: Tracefinity traces and emits bins/SVGs; OpenSCAD plus an upstream Gridfinity block turns outlines into bins; SolidCraft is CAD and MCP; the existing layout tool does layout. The flake owns packaging, glue and the missing outline→drawer-scale artifact. | Research found every piece but one already exists and is maintained; the one gap is outline(s) to a drawer-size foam sheet (clearance, packing, DXF). |
| D3 | Tracefinity is packaged from source at tag `0.12.0` (not `main`), as a nixpkgs Python 3.12 environment plus the Next standalone build from its lockfile (`pnpm.fetchDeps`, pnpm 10). Not its container image. | No setuid on this host (rootless podman fails at newuidmap), and a source package is pinned by `flake.lock`. Tag `0.12.0` (2026-12-18) is the release; `main` is 7 commits ahead. |
| D4 | Tracefinity runs CPU-only: `TRACEFINITY_ONNX_PROVIDER=cpu`, `TRACERS=isnet,birefnet-lite`. InSPyReNet is excluded from the default build. | Upstream supports only CPU or CUDA for its ONNX models; AMD is explicitly unsupported. `inspyrenet` is the only tracer needing torch and `transparent-background`, which nixpkgs lacks, and it needs a writable checkpoint home; `isnet` (0.8 s) and `birefnet-lite` (3.6 s, best on shiny metal) cover the hobby case. Host has 31 GB RAM, BiRefNet-Lite peak ~13 GB. |
| D5 | Model weights are fixed-output derivations (`u2netp` 4.6 MB, `isnet-general-use` 179 MB, `birefnet-general-lite` 224 MB) seeded into the state dir at start, so boot and trace need no network. | Rembg downloads from GitHub at first use and verifies md5; in a NixOS service with a read-only store that download fails instead of pinning. md5s are in `docs/research/tracefinity-packaging.md` §3. |
| D6 | Local inference on the RX 9070 XT is deferred to its own milestone (M6). M1 is CPU-only; no GPU promise is made for tracing. | ONNX Runtime on AMD now means the MIGraphX EP, which Tracefinity does not register, and nixpkgs pairs ROCm 7.2.4 with an ORT built without it. WSL2 GPU compute needs `librocdxg`, which nixpkgs does not package (NixOS-WSL #655) and WSL Vulkan on RDNA4 is broken (#42301). |
| D7 | RealityScan stays on Windows. The flake owns only the mesh handoff folder and its checks; a Windows-side batch script drives `RealityScan.exe -headless`. | RealityScan 2.2 (Jun 2026) supports AMD GPUs on Windows only, explicitly including the RX 9070 XT; the Linux build is NVIDIA-only and Wine-wrapped. Free under $1M revenue; Epic account; mesh-only exports, not watertight; scale by typed distance. |
| D8 | SolidCraft enters as the upstream flake input pinned to tag `v0.68.0`. Headless `solidcraft-cli` (MCP over stdio, or loopback HTTP on `/mcp` with a bearer token) is the integration surface; the GUI is a Windows-side app. | Upstream ships its own flake and CLI; WSLg is undocumented for this app and the distro's GPU driver stack is not reliable, while the headless CLI needs no window and no GPU. |
| D9 | Governance is inherited from phoenix: OpenSpec for every behaviour change (`nix run .#openspec`), `nix flake check` as the gate, git-hooks pre-commit, treefmt/nixfmt, statix/deadnix as hooks. | Same principles as the existing repositories; the gate and the change record are the two things the owner judges work by. |
| D10 | Our own generators emit STL/3MF (OpenSCAD) and 1:1 SVG/DXF (ezdxf, shapely). No STEP output from own code. | `cadquery` and `build123d` are absent from nixpkgs; STEP from SolidCraft is the escape hatch. |
| D11 | M1 is "Tracefinity, Nix-run": the flake skeleton plus Tracefinity packaged and proven end to end. | Defaulted after the interview timed out; it is the pipeline's entry point, the most uncertain packaging, and every later milestone consumes its output. |
| D12 | No container path. Services are plain Nix processes under a launcher (M1) and a systemd module for phoenix later. | Rootless podman has no newuidmap on this host; containers add a state-layer the owner does not want. |

## Resolved by research

| Question | Finding | Consequence | Report |
| --- | --- | --- | --- |
| Is SolidCraft open source? | Yes, `MIT OR Apache-2.0` (brand assets excluded); source `tangency-labs/solidcraft`; ships its own flake. | Can be a flake input built from source; telemetry off via `DO_NOT_TRACK=1`. | `docs/research/solidcraft.md` |
| Does SolidCraft need a model? | It ships none; needs native tool calling; issue #4851 recommends Muse Glimmer 30B at ~16 GB (11/11 v1, 7/12 v2); a comment reports `deepseek-v4.1-flash` 12/12 at 0.60.1 via OpenRouter. | LLM choice is a benchmark (`solidcraft-cli bench-assistant`), not a guess; run it in M5. | `docs/research/solidcraft.md` §6 |
| Can RealityScan use the 9070 XT? | Yes on Windows since 2.2 (RDNA4 listed); Linux build is NVIDIA-only. | Windows-side tool; CLI/headless supported after one GUI sign-in under the same user. | `docs/research/realityscan.md` |
| Can the 9070 XT speed up tracing? | Not without patching Tracefinity: provider gate is `auto|cuda|cpu`; AMD means MIGraphX EP, untested for IS-Net/BiRefNet and misaligned with nixpkgs ROCm. | CPU is the supported path; GPU only enters via tool naming (Ollama) or a future local LLM. | `docs/research/amd-rocm-wsl.md` §4–5 |
| Can GPU compute run in this WSL2 NixOS guest? | ROCm on WSL2 needs ROCDXG (`librocdxg`), not packaged in nixpkgs, NixOS-WSL #655 open; WSL Vulkan (Mesa dzn) fails D3D12 device creation on the RX 9070 XT (#42301). | Any local-LLM milestone must either package `librocdxg` (spike) or run the server on Windows. | `docs/research/amd-rocm-wsl.md` §2 |
| What fits in 16 GB VRAM? | 9–14B dense Q4: 50–90 tok/s; 27–30B dense Q4 (16–18 GB) does not fit; 27B Q3 ~30–40 tok/s; Vulkan wins token generation ~10–15%, ROCm wins prefill. | M6 picks a model that fits, not one promoted above its tier; `pkgs.llama-cpp-vulkan` is the default package. | `docs/research/amd-rocm-wsl.md` §6 |
| What does nixpkgs 26.11 have? | `python312` with rembg 2.0.85, onnxruntime 1.27.1, opencv4, shapely, manifold3d 3.5.4, trimesh, ezdxf, pillow-heif, fastapi, uvicorn; `nodejs_24` 24.21.0, `pnpm_10` 10.34.5; `openscad` 2021.01 and `openscad-unstable`; `openspec` 1.14.1; `prusa-slicer`, `orca-slicer`, `bambu-studio`, `freecad`. No `transparent-background`, `cadquery`, `build123d`. | D4 and D10 follow. Pin `manifold3d <4` (3.5.4 is in range). | `docs/research/tracefinity-packaging.md` §2; `docs/research/gridfinity-foam.md` §2 |
| Does Tracefinity need a database or nginx? | No database; JSON stores under `STORAGE_PATH`. nginx on :3000 fronts uvicorn 127.0.0.1:8000 and Next standalone node 127.0.0.1:3001. `u2netp.onnx` loads at backend import. | State dir layout and the three-process launcher are fixed; health is `GET /health` on 8000. | `docs/research/tracefinity-packaging.md` §4–5, §8 |
| What is the real shadowfoam cut? | Official method: scalpel held at 90°, trace the tool, re-cut to depth, leave ~10 mm base, peel layers; 5 mm minimum spacing. The 45° angle is a router-cut Kaizen bevel. | Foam sheet output is a 1:1 top contour per tool; an optional second, inset contour is offered for router bevels, never assumed. | `docs/research/gridfinity-foam.md` §4 |
| Is there an existing complete tool? | `wcscr/pocketry` (AGPL-3.0) does photo→outline→bin→SVG/DXF with a Node CLI; `andymai/gridfinity-layout-tool` (AGPL-3.0) does layout with a JSON schema; `ntindle/gridfinity-space-optimizer` (MIT) emits a 1:1 foam DXF/SVG. | Study them before building M4; do not copy AGPL code into this flake; the generator we add stays small (outline→sheet). | `docs/research/gridfinity-foam.md` §1, §3 |

## Still open (working default unless the owner vetoes)

| # | Question | Working default | Resolved by |
| --- | --- | --- | --- |
| O1 | Repo name | `toolgrid` | Owner, any time before M1 commit |
| O2 | Tracefinity runtime form | On-demand `nix run .#tracefinity -- --data-dir DIR`; always-on systemd only when phoenix imports the flake (M7). | M1, revisited in M7 |
| O3 | Tracefinity pin | Tag `0.12.0` | M1 (bump = `nix flake update`) |
| O4 | Where app data lives | `${XDG_DATA_HOME:-~/.local/share}/toolgrid`, overridable with `--data-dir` | M1 |
| O5 | First custom artifact | `outline2foam`: SVG outlines + drawer W×H×thickness → 1:1 SVG + DXF (M2) | M2 |
| O6 | Whether `outline2bin` is needed at all | **Resolved — not needed.** Tracefinity auto-sizes a bin from the tool as `ceil((dim + 2·cutout_clearance + 2·max(wall, 2.6 lip) + 0.5)/42)`; `layout.bin_cells` now reproduces that without a server, and `e2e-tracefinity` asserts the live API's `bin_config.grid_x/grid_y` equals the planner's prediction for the traced fixture. Tracefinity also takes several `tool_ids` per bin, so multi-tool bins exist upstream. M3 closed unbuilt. | M3 (closed) |
| O7 | Local LLM serving host | Decide in M6 between `librocdxg` in WSL and a Windows-side llama.cpp Vulkan server | M6 |
| O8 | Model for the SolidCraft assistant | Run `solidcraft-cli bench-assistant` on the pinned version with the candidates (Surplus deepseek-v4.1-flash; local Muse Glimmer 30B Q3 / Qwen3.8 27B Q3) | M5 |

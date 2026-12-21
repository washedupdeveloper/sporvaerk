# Architecture

One pipeline, two machines. Everything that needs Linux, Nix or a loopback service lives in
the WSL2 NixOS guest; the two programs that cannot be packaged there run on Windows and
exchange files with the guest.

```mermaid
graph LR
  subgraph Windows["Windows 11 host (RX 9070 XT)"]
    Phone["Phone camera on a fixed mount"]
    RS["RealityScan 2.2<br/>photogrammetry (AMD GPU)"]
    SCGUI["SolidCraft desktop GUI<br/>(optional, CAD)"]
    Slicer["Slicer"]
  end

  subgraph WSL["WSL2 NixOS guest (sporvaerk flake)"]
    TF["Tracefinity 0.12.0<br/>nginx :3000 / uvicorn :8000 / Next :3001<br/>CPU ONNX: isnet, birefnet-lite"]
    O2F["outline2foam (M2)<br/>shapely + ezdxf"]
    O2B["outline2bin (M3, optional)<br/>openscad-unstable"]
    PLAN["drawer layout planner (M4)"]
    SCD["solidcraft-cli (M5)<br/>headless CAD + MCP stdio"]
    LLM["local LLM (M6)<br/>llama.cpp / ollama (Vulkan or ROCm)"]
  end

  Shared["~/tools-data (shared folder)"]
  Phone -->|"photo on calibration paper"| Shared
  Shared --> TF
  TF -->|"outlines JSON/SVG, bins STL/3MF"| Shared
  Shared --> O2F
  Shared --> O2B
  O2F -->|"1:1 SVG/DXF"| Shared
  O2B -->|"STL/3MF"| Shared
  Phone -->|"photo sets of complex objects"| RS
  RS -->|"OBJ/GLB/STL mesh + scale"| Shared
  Shared --> SCGUI
  Shared --> SCD
  LLM -.->|"OpenAI-compatible :11434"| TF
  LLM -.->|"assistant endpoint"| SCGUI
  LLM -.->|"HTTP"| SCD
  Shared --> Slicer
  TF --> PLAN
  PLAN --> O2F
```

## Components

| Component | Where | What it does | Interface | Milestone |
| --- | --- | --- | --- | --- |
| Tracefinity (`tracefinity/tracefinity` 0.12.0, MIT) | WSL | Photo → traced outline → tool library → Gridfinity bin STL/3MF + SVG | HTTP web UI on a loopback port; JSON files under its storage dir | M1 |
| `outline2foam` (ours) | WSL | Outline SVGs + drawer W×H + foam thickness + clearance → one 1:1 cut sheet (SVG, DXF) with a panel layer and pocket layers | `nix run .#outline2foam -- …` | M2 |
| `outline2bin` (ours, conditional) | WSL | Outline → Gridfinity bin pocket via OpenSCAD (`wromijn/openscad-gridfinity-block` or `kennetek/gridfinity-rebuilt-openscad` as inputs) | `nix run .#outline2bin -- …` | M3 |
| Drawer layout planner (ours) | WSL | Drawer dimensions + chosen tools → gridfinity grid placement + foam panel assignment; JSON record | `nix run .#layout -- …` | M4 |
| SolidCraft CLI (upstream flake, `v0.68.0`) | WSL | Headless parametric CAD; MCP server over stdio or loopback HTTP; STEP/STL/3MF/DXF export | `solidcraft-cli mcp`, `run`, `export` | M5 |
| `outline2tray` (ours) | WSL | Tracefinity outline SVGs → SolidCraft Gridfinity bin (pinned Gridfinity plugin 1.7.6, solid, stacking lip) with the outlines buffered and cut into the top face | `nix run .#outline2tray -- --out DIR --tool-depth MM OUTLINE.svg…` | M8 |
| `tray2foam` (ours) | WSL | Rebuild an `outline2tray` bin as a 1:1 shadow-foam cut sheet: panel = the bin's outer footprint, pockets at the tray's positions, depth/base recorded | `nix run .#tray2foam -- --tray DIR --out DIR [--foam 30]` | M9 |
| RealityScan 2.2 (Epic, free < $1M revenue) | Windows | Photo set → triangle mesh, scaled by a typed distance | `RealityScan.exe -headless` / `.rscmd`; files | M7 |
| Local LLM (llama.cpp / ollama) | TBD in M6 | Tool naming for Tracefinity (`TOOL_LABEL_PROVIDER=ollama`); assistant for SolidCraft | OpenAI-compatible HTTP on loopback | M6 |

## Data contracts

| Artifact | Producer | Consumer | Shape |
| --- | --- | --- | --- |
| Photo | phone | Tracefinity, RealityScan | JPEG/HEIC; top-down, A4/Letter calibration paper in frame |
| Tracefinity outline | Tracefinity | `outline2foam`, `outline2bin` | Closed polygon in mm, per-tool SVG (`SVG export`) and the JSON tool library under the storage namespace |
| Bin | Tracefinity / `outline2bin` | slicer | STL or 3MF, Gridfinity 42 mm grid |
| Foam cut sheet | `outline2foam` | scalpel / router / laser | DXF (R12/2010) + SVG at 1:1 mm; layers: `panel`, `pocket`, `label` |
| Drawer layout | planner | slicer, `outline2foam` | JSON: drawer W×H×depth, grid origin, bin placements, tool→pocket assignments |
| Mesh from scan | RealityScan | SolidCraft, `outline2bin` | OBJ/GLB/STL; not watertight by default; scaled by typed distance or scale bar |
| Design | SolidCraft | slicer, STEP consumers | `.sc` plus STL/3MF/STEP exports |
| Tray | `outline2tray` (M8) | slicer, SolidCraft | `bin.stl`, `bin.step`, `bin.sc`, `script.json`, `manifest.json` (bin cells/units, plugin id+approval, pockets) |
| Foam sheet from a tray | `tray2foam` (M9) | scalpel / router / laser | `sheet.dxf`, `sheet.svg`, `manifest.json` (panel = bin outer footprint, pockets at tray positions, `cut.tool_depth_mm`/`cut.base_mm`) |

## Flake outputs (target, M1 onward)

| Output | Names |
| --- | --- |
| `packages.<sys>` | `tracefinity`, `tracefinity-frontend`, `tracefinity-models` (FODs), `solidcraft`, `solidcraft-cli`, `outline2foam`, `outline2tray`, `tray2foam`, `gridfinity-plugin` |
| `apps.<sys>` | `tracefinity` (launcher with `--help`), `outline2foam`, `outline2tray`, `tray2foam`, `solidcraft-cli`, `openspec`, `slicer` |
| `checks.<sys>` | `tracefinity-package`, `tracefinity-surface`, `e2e-tracefinity`, `unit-outline2foam`, `openspec`, `shape`, `hooks` |
| `formatter.<sys>` | treefmt (nixfmt) |
| `devShells.<sys>` | python, openscad-unstable, git-hooks, statix, deadnix, openspec |

One nixpkgs input pinned by `flake.lock`. SolidCraft is a second input whose nixpkgs follows
ours; its own derivation builds Rust from source, so the first build is long and is cached by
the machine's binary cache afterwards.

## Hard limits inherited from the platform

- **GPU compute in the guest is not available out of the box.** WSL2 has no `/dev/kfd`; ROCm
  reaches the GPU through `librocdxg`, which neither nixpkgs nor NixOS-WSL ships; Vulkan in
  WSL on RDNA4 currently fails at D3D12 device creation. Tracing is CPU (the vendor's
  supported path); a local LLM must be served either from Windows or after a `librocdxg`
  spike.
- **Tracefinity is single-process state.** One uvicorn worker, in-memory JSON stores, no
  database; edits to the storage dir while the service runs are overwritten. Stop before
  restoring.
- **Tracefinity downloads model weights at runtime unless pre-seeded.** `u2netp.onnx` loads
  at backend import, so a missing file is a boot failure offline.
- **RealityScan is Windows-only on AMD**, needs an Epic account and one GUI sign-in before
  headless runs, and exports meshes, not B-rep. Scale is not inherent to photogrammetry: a
  scale bar or typed distance is mandatory.
- **No STEP from our code** (no CadQuery/build123d in nixpkgs). SolidCraft covers STEP.
- **SolidCraft desktop GUI in WSLg is untested**; the documented WSL2 path is the headless
  CLI inside WSL, or the Windows app with an agent in WSL.

## Non-goals

Re-tracing (Tracefinity), a CAD kernel (SolidCraft), a layout web UI (`andymai/gridfinity-layout-tool`),
a slicing UI (existing slicers), photo processing beyond what the tracers do.

# sporvaerk — project decisions

Standing decisions any session needs without knowing a change name. The evidence for each
lives in `DECISIONS.md` and the change that made it; the plan is `MILESTONES.md`.

## What this repository is

Packaging and glue for a hobbyist tool-storage pipeline: phone photo -> traced outline
(Tracefinity) -> Gridfinity bin (STL/3MF) and shadowfoam cut sheet (1:1 SVG/DXF), with
SolidCraft for CAD. It is a flake of its own under `~/projects/sporvaerk`; phoenix consumes
it later as a pinned input.

## Standing rules

- **One platform: `x86_64-linux`.** A system is advertised only with a gate that proves it.
- **Reuse over rebuild.** Tracefinity traces; OpenSCAD generates bins; SolidCraft is CAD;
  `andymai/gridfinity-layout-tool` owns layout. This repo owns packaging, glue and the
  outline -> drawer-scale foam sheet.
- **Tracefinity is CPU-only** (`TRACEFINITY_ONNX_PROVIDER=cpu`, `TRACERS=birefnet-lite,isnet`).
  Upstream supports CPU or CUDA only; `inspyrenet` is excluded because it is the one tracer
  needing torch and `transparent-background`, which nixpkgs lacks.
- **Tracefinity state is JSON, not a database**: one uvicorn worker, everything under
  `STORAGE_PATH`; `u2netp.onnx` loads at backend import, so the model files must be present
  before boot. Weights come from fixed-output derivations and are seeded into the state dir.
- **Windows hosts what cannot run here**: RealityScan (AMD GPU support is Windows-only) and
  the SolidCraft GUI. The guest owns the code and the files; the boundary is a folder
  (`ARCHITECTURE.md`).
- **No package manager at run time.** A tool is a nixpkgs package or a flake output; a
  downloaded input is a fixed-output derivation.
- **Code and data live in WSL2; GPU-heavy programs may run on Windows** when the guest cannot
  reach the GPU (owner's decision, 2026-12-19).

## Flake mechanics that bit

- A file imported from `perSystem` must be a module (set `packages`, `apps`, `checks` at top
  level), never `_: { perSystem = ...; }` — that nests `perSystem` inside `perSystem` and
  fails as "The option `perSystem.x86_64-linux.perSystem` does not exist".
- `./.` is lexical only in `flake.nix`; pass `root` through `_module.args` and never through
  an `import` argument (a store path is string-like and `fileset.toSource` refuses it).
- `nix flake lock` needs GitHub API; when it is rate-limited (HTTP 403 on `commits/HEAD`), a
  lock file can be assembled from the phoenix lock's own pinned nodes, provided the `original`
  attrs match the `url` written in `flake.nix` (nixpkgs as the channel tarball, the rest as
  plain `github:`).
- A docs-only change (no spec delta) needs a `.openspec.yaml` in the change folder with BOTH
  `schema: spec-driven` and `skip_specs: true`: without `schema` openspec refuses the metadata
  ("Invalid input: expected string, received undefined"), ignores `skip_specs`, and the gate's
  `openspec` check fails on "Change must have at least one delta".

# sporvaerk

**Status:** planned, not built (2026-12-19). This repository holds the plan only. The first
line of Nix is milestone M1.

Storage for a real tool collection in drawers of any dimension: Gridfinity bins (FDM printed)
and shadowfoam cut-outs (scalpel or router). Photos of tools become traced outlines; outlines
become bins, foam cut sheets and CAD parts. The flake packages the pipeline and the glue that
no upstream project provides, and leaves tracing, bin generation, layout and CAD to the tools
that already do them.

## Hard requirements

- Runs on the WSL2 NixOS guest (`workstation`), `x86_64-linux` only. Other systems stay
  commented in `systems` until someone enables and gates one.
- `flake-parts`: outputs are modules under `nix/`, one nixpkgs input, pinned by `flake.lock`.
- No `pip`, `npx`, `uv` or `curl | sh` at run time. Every tool is a nixpkgs package or a flake
  output; every download that feeds a build is a fixed-output derivation.
- `nix flake check` is the gate. Every behaviour change is an OpenSpec change with a delta,
  tests written first, and an evidence row per task.
- The Windows host boundary is deliberate: RealityScan and the SolidCraft GUI run on Windows
  (see `ARCHITECTURE.md`). The flake owns the handoff, not those programs.
- LF line endings (`.gitattributes`, `.editorconfig`).

## Docs

| Document | Covers |
| --- | --- |
| `DECISIONS.md` | Locked choices, findings that resolved questions, open items with defaults |
| `ARCHITECTURE.md` | Components, data flow, the WSL/Windows boundary, target flake layout |
| `MILESTONES.md` | M0–M7, each with deliverables and the command that proves it |
| `RESEARCH.md` | The research reports in `docs/research/` and what changed the design |
| `docs/workflow.md` | The physical and digital procedure: capture, measure, trace, verify, cut |
| `docs/research/` | Six research reports, kept as the evidence base |

## Target layout

```
flake.nix                 inputs, systems = [ "x86_64-linux" ]
nix/
  packages.nix            tracefinity, outline2foam, solidcraft (from its upstream flake)
  apps.nix                one app per tool, verbs where a tool has several
  checks.nix              the gate: builds, unit, e2e
  devshell.nix            python, openscad, openspec, linters
  hooks.nix               pre-commit: line endings, whitespace, large files
  treefmt.nix             nixfmt
  shape.nix               structural rules (root files, reachability)
openspec/                 bootstrapped in M1; changes/ and specs/
tests/                    pytest suites and fixtures (photo, outlines, traced JSON)
docs/                     plan, workflow, research
bin/                      gate and commit-msg helpers only
```

## Non-goals

- A tracer, a parametric CAD kernel, or a layout web app. Tracefinity, SolidCraft, OpenSCAD
  and the existing Gridfinity layout tool do those better than a rebuild would.
- STEP files from our own generator. CadQuery and build123d are not in nixpkgs, and STEP would
  need a network resolver; SolidCraft converts STL to STEP if one is ever needed.
- Driving RealityScan or the SolidCraft GUI from Nix. Both are outside the flake's control
  plane; their interfaces are folders and files.

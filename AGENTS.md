# AGENTS.md

How to work in this repository. `README.md` maps the docs; `DECISIONS.md` records choices and
the alternatives rejected. This is the part needed *before* editing.

## Verify

```bash
nix flake check --keep-going   # the gate: every check, and the printed count
nix fmt                        # formatting (nixfmt)
nix develop                    # the pinned toolchain: python 3.13 (ezdxf, shapely, svgpathtools,
                               # trimesh, pytest), openscad-unstable, openspec, statix, deadnix
```

**The devshell or a flake app is the only environment for local work.** `nix develop -c <cmd>`
for tests and one-off commands (`nix develop -c pytest tests/`), `nix run .#<app>` for the
tools this flake ships, `nix shell .#<package> -c <cmd>` for nothing else. Nothing is installed
into a profile and no `pip`/`npx`/`uv` runs outside `flake.lock`. Every version resolves from
the one nixpkgs pin, and `checks.pins` fails the gate when `nix flake update` moves one of them
without the literal in `nix/checks.nix` being edited in the same commit.

`nix flake check` prints "running N flake checks"; read `N`, not just the verdict. A run that
reports 0 executed proves nothing about a changed tree. `statix`, `deadnix` and `treefmt` are
pre-commit hooks, not part of `nix fmt`'s verdict — the hooks run on commit and again as
`checks.pre-commit`.

## Layout

| Path | Holds |
| --- | --- |
| `flake.nix` | inputs, `systems`, the `perSystem` block |
| `nix/` | per-system modules: `perSystem.*` outputs, one file per output family |
| `openspec/` | changes (`changes/<name>/`) and live specs (`specs/<capability>/`) |
| `tests/` | fixtures and check scripts that need a tree copy |
| `docs/` | workflow, research reports, usage pages |
| `*.md` at root | plan: README, DECISIONS, ARCHITECTURE, MILESTONES, RESEARCH |

A per-system file in `nix/` is imported inside `perSystem`, so it sets `packages`, `apps`,
`checks`, `treefmt`, `pre-commit` directly — not `perSystem.*`. `./.` is lexical only in
`flake.nix`; elsewhere take `root` from `_module.args` (a path that crosses an `import` turns
into a store path, which `fileset.toSource` refuses).

## Core modules (sporvaerk's additions)

One implementation per rule, each with its own unit test — extend these instead of adding a
second copy (the sporvaerk code lives in `patches/tracefinity-core-dedupe.patch` and the
milestone patches before it):

| Rule | Frontend | Backend |
| --- | --- | --- |
| photo with draggable handles (drag, zoom at cursor, pan) | `components/ImageHandleEditor.tsx` + pure maths in `lib/imageEditor.ts`; `PaperCornerEditor`, `ReferenceScaleEditor` are wrappers | — |
| scale from a point pair (`mm/px = length / px`, 5 px minimum) | `lib/reference.ts` | `services/image_processor.py` `reference_scale_factor` |
| thickness from a side profile (round up to 0.1 mm) | `lib/thickness.ts` | `services/thickness.py` (`thickness_mm`, `profile_extremes`) |
| pocket depth (`override -> thickness -> cutout_depth`, 5 mm floor, max depth) | `lib/pocketDepth.ts` (`clampPocketDepth`, `resolvePocketDepth`) | `services/thickness.py` `effective_depth_override` + `_resolve_pocket_depth` in `stl_generator_manifold.py` |
| drag limit bisection against padding / walls | `lib/padding.ts` (`clampBodyTranslation`, `clampTranslation` delegates; `clampDeltaToWall` holds a cutout inside the wall from any start) | — |
| rotation by drag (quarter-turn magnet, Shift frees, readout badge) | `lib/rotation.ts` (`dragTargetDegrees`, `dragRotation`, `rotationReadoutAnchor`); `RotationControl` in `BinEditorToolbar.tsx` | — |
| text label box (hit rect, frame, badge anchor) | `lib/labels.ts` (`labelHitBox`) | — |
| layout extent for auto-size (tools + channels) | `lib/cutouts.ts` (`layoutExtentMm`) | — |
| channel footprint + wall keep-out clamp (drag, nest, optimise) | `lib/cutouts.ts` (`cutoutFootprint`), `lib/padding.ts` (`clampDeltaToWall`) | `services/nesting.py` (`channel_half_extents`, `clamp_channels_to_wall`) |
| cutters held inside the bin interior | — | `_clip_to_interior` (pockets) and `_clip_cutter_to_interior` (channels, channel chamfer) in `stl_generator_manifold.py` |
| finger-hole outline (flat shapes) | — | `stl_generator_manifold.py` `_hole_outline_cs` (cutter + chamfer) |
| tool outline from a photo, measure-handle snap (rim, tip/back, Shift 45°) | `lib/toolOutline.ts` (`toolOutline`, `toolExtremes`, `nearestOutlinePoint`, `nearestExtreme`, `constrainAngle`, `loadToolOutline`); `ImageHandleEditor` `snapToToolOutline` | — |

## Conventions

- **No package manager at run time.** No `pip install`, `npx`, `npm install -g`, `uv` or
  `curl | sh`. A tool is a nixpkgs package or a flake output; a downloaded input is a
  fixed-output derivation with a hash.
- **Everything is tracked before Nix sees it.** `nix build`, `nix run` and `nix flake check`
  read the git-tracked tree; `git add` first or you test the previous revision.
- **LF only.** `.gitattributes` and `.editorconfig` enforce it; the hook repairs it on commit.
- **Commit text is short.** Subject <= 72 chars, imperative, no period; a body is at most
  What / Why / Proof.
- **The WSL/Windows boundary is deliberate.** Tracefinity, the generators and `solidcraft-cli`
  run in the WSL2 NixOS guest; RealityScan and the SolidCraft GUI run on Windows and exchange
  files through a folder. See `ARCHITECTURE.md`.
- **No dead code.** A commented-out block says why it is kept, or it is deleted.

## Specs (OpenSpec)

A behavior change starts in `openspec/changes/<name>/` (proposal, spec delta, tasks), not in
code. `openspec list --specs` before proposing; `openspec validate <name> --strict` before
applying and before archive; `openspec archive <name> --yes` when the work lands.
Procedure: the `openspec` skill. Pure refactors and dependency bumps set `skip_specs: true`.

The CLI comes from the flake — `nix run .#openspec -- <command>` — so the version is the one
in `flake.lock` and nothing is installed into a profile.

**Spec first, test second, both before the code.** A change states what the system must do as
requirements with scenarios; each scenario becomes a check whose name states it; each task
names the command that proves it. A requirement without a check is a wish, and a task without
an evidence command is unproven.

**Done means archived.** A change with every task ticked is finished; archive it in the same
commit as the last task. A decision is a row in the change's `design.md` (option taken,
rejected, falsifier); a verdict is a row in `tasks.md` `## Evidence` (claim, command, result).

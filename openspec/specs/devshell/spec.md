# devshell Specification

## Purpose

One pinned environment for local work: a devshell carrying the flake's Python 3.13
generator environment, openscad and openspec, and a check that fails the gate when a
`nix flake update` moves a pinned version without the tree recording it.

## Requirements

### Requirement: The flake exposes a devshell with the pinned toolchain

The flake SHALL expose a default devshell that carries the pinned Python environment
(ezdxf, shapely, svgpathtools, trimesh, pytest), `openscad-unstable`, `openspec` and the
Nix linters, so local work runs against the same versions the checks use.

#### Scenario: The devshell's python imports the generator dependencies

- **WHEN** a user runs `nix develop -c python -c 'import ezdxf, shapely, svgpathtools, trimesh'`
- **THEN** the command exits 0 and `python --version` reports 3.13.

#### Scenario: The devshell carries openscad

- **WHEN** a user runs `nix develop -c openscad --version`
- **THEN** the command prints the `openscad-unstable` version from the pin and exits 0

### Requirement: A check reports the pinned versions and fails on drift

`checks.pins` MUST print the resolved version of python, nodejs, pnpm, openspec, openscad,
nginx, rembg, onnxruntime, manifold3d, shapely, ezdxf, svgpathtools and trimesh, and MUST
fail when any resolved version differs from the literal recorded in the tree.

#### Scenario: The pin report lists every pinned tool

- **WHEN** `nix build .#checks.x86_64-linux.pins` runs
- **THEN** its output has one `tool version` line per pinned tool and the build succeeds

#### Scenario: The pin check can fail

- **WHEN** the check's own comparer is called with a value that differs from the resolved one
- **THEN** the comparer returns non-zero, and the check asserts that before it passes

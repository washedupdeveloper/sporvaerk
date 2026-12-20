# Pinned toolchain and the devshell

## Why

Local development and testing must run in one pinned environment. The flake already pins
nixpkgs in `flake.lock`, but nothing in the tree said which interpreter, Node, openscad or
Python packages a task was built against, and the devshell carried only the git and lint
tools. A `nix flake update` could move python or rembg silently and the gate would stay
green.

## What Changes

- `packages.sporvaerk-dev-python`: a python3.13 environment with the generator and test
  dependencies (ezdxf, shapely, svgpathtools, trimesh, numpy, pillow, pytest), from the
  flake's pin.
- `devShells.default` gains that environment, `openscad-unstable`, and installs the
  pre-commit hooks on entry; it is the only environment for local work.
- `checks.pins`: prints the resolved version of every pinned tool and fails on drift from
  the literals the tree records; self-tests that it can fail.
- `checks.dev-python-imports`: imports the dev environment's packages and prints their
  versions.
- `AGENTS.md` states the rule: devshell or `nix run`, never an install into a profile.

## Out of scope

- M2 `outline2foam` itself (scaffolded as `openspec/changes/m2-outline2foam`).
- Adding `openscad` to the runtime closure: it is a dev/test tool until `outline2bin` (M3).

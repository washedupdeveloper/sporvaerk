# Tracefinity, Nix-run

## Why

The first slice of the tool-storage ecosystem: a flake of its own that can run Tracefinity
locally in the WSL2 NixOS guest so photos of tools become traced outlines and Gridfinity bins
without any cloud service. Everything later in the plan (foam sheets, layout, SolidCraft)
consumes the outlines this slice produces, and packaging it is the least certain part: no Nix
files upstream, no release tarball, a container image this host cannot run (no setuid, so
rootless podman fails at `newuidmap`).

## What Changes

- A flake-parts flake with one system (`x86_64-linux`), pinned nixpkgs, git-hooks, treefmt,
  a devshell, the `openspec` app and the `openspec` / `pre-commit` / `treefmt` checks.
- `packages.tracefinity`: Tracefinity at tag `0.12.0` built from source — a nixpkgs Python
  3.12 environment and the Next.js standalone build from the lockfile — with model weights as
  fixed-output derivations.
- `apps.tracefinity`: a launcher that seeds weights into a state directory, starts the three
  processes (uvicorn, Next server, nginx) on loopback and kills them on exit; `--help` starts
  nothing.
- Checks that prove it: the package builds, `--help` is side-effect free, and an end-to-end
  run with the network off traces a fixture photo with the local `isnet` model, saves a tool,
  and generates a bin STL.

## Out of scope

- `birefnet-lite` in the default tracer list: it is packaged-available, but the end-to-end
  check exercises `isnet` only (2 GB RAM, ~0.8 s); `birefnet-lite` is listed for the user to
  select in the UI.
- `inspyrenet` and torch (see `openspec/project.md`).
- A systemd unit (M7), `outline2foam` (M2), SolidCraft (M5).
- An admin account: the first-run setup page creates it. The launcher does not provision one.

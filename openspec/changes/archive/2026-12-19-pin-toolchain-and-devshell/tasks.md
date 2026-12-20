# Tasks — pin-toolchain-and-devshell

- [x] 1.1 `packages.sporvaerk-dev-python`: python3.13 env with ezdxf, shapely, svgpathtools, trimesh, numpy, pillow, pytest; `checks.dev-python-imports` imports them.
  prove: `nix build --no-link -L .#checks.x86_64-linux.dev-python-imports`.
- [x] 1.2 `devShells.default` carries the dev python, openscad-unstable, openspec, statix, deadnix, jq, git.
  prove: `nix develop -c python -c 'import ezdxf, shapely, svgpathtools, trimesh'` and `nix develop -c openscad --version`.
- [x] 1.3 `checks.pins` prints the resolved versions and fails on drift, with a self-test that the comparer can fail.
  prove: `nix build --no-link -L .#checks.x86_64-linux.pins`.
- [x] 1.4 `AGENTS.md` states the devshell/ephemeral rule; gate green and change archived.
  prove: `nix flake check --keep-going` and the check count.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Dev python imports the generator deps and prints their versions | `nix build --no-link -L .#checks.x86_64-linux.dev-python-imports` | `ezdxf 1.4.4, shapely 2.1.2, svgpathtools 1.8.0, trimesh 5.1.1, numpy 2.5.3, pillow 12.3.0, pytest 9.1.1`; `PASS dev python imports the generator dependencies` |
| Devshell python is 3.13 with the imports | `nix develop -c python -c 'import ezdxf, shapely, svgpathtools, trimesh; print(sys.version...)'` | `3.13.16` |
| Devshell carries openscad | `nix develop -c openscad --version` | `OpenSCAD version 2026.07.20-unstable` |
| Pin report lists every pinned tool and can fail | `nix build --no-link -L .#checks.x86_64-linux.pins` | 13 `tool version` lines (python 3.13.16 … trimesh 5.1.1); self-test passes (comparer rejected 0.0.0) |
| Gate with the new checks | `nix flake check --keep-going` | `running 4 flake checks… all checks passed!` (4 uncached of 8: `dev-python-imports, e2e-tracefinity, openspec, pins, pre-commit, tracefinity-surface, treefmt, unit-backend-imports`) |

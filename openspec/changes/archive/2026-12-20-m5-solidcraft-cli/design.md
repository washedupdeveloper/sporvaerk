# Design — m5-solidcraft-cli

## Decisions

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| D1 | Package the official **v0.68.0 CLI-only release tarball** as a fixed-output derivation (hash from the release's `SHA256SUMS.txt`), wrapped with telemetry/update-check off. | (a) `inputs.solidcraft` flake at tag `v0.68.0` (rev `97d97b0`) built with upstream's `buildRustPackage`: kernel OOM-killed `rustc` at **12.8 GiB** anon RSS on the 15.9 GB guest (`dmesg`: `Out of memory: Killed process … (rustc)`), exit 101 at bin `solidcraft`. (b) CLI-only crate (`-p solidcraft-cli`, `CARGO_BUILD_JOBS=4`): after ~25 min the WSL guest stopped responding (`Wsl/Service/WSAETIMEDOUT`) at 15.2 GB used; had to `wsl --terminate`. (c) keep the upstream flake input for a later retry: removed, unused with the tarball route. | `nix build .#packages.x86_64-linux.solidcraft-cli` builds from the pinned tarball; `solidcraft-cli --version` → `solidcraft-cli 0.68.0`. `ldd`: only `linux-vdso`, `libgcc_s`, `libm`, `libc`; `autoPatchelfHook` reports `0 dependencies could not be satisfied`. |
| D2 | MCP proof = stdlib probe (`tests/solidcraft_probe.py`) run in the sandbox as `checks.solidcraft-mcp`; asserted tools `find_commands`, `call_command`, `batch`, `measure`, `inspect_design` present, list printed to the check log. | `npx`/MCP client dependency (a second package manager at gate time); GUI screenshot tool (needs a display). | Check output: `SERVER: solidcraft 0.68.0 protocol=2025-06-18`, 10 tools (`find_commands call_command batch run_script inspect_design measure body_topology screenshot pending skill_reference`), `PASS mcp handshake and tool list`. Same handshake verified from Windows through `wsl.exe -d NixOS -- … mcp --headless`. |
| D3 | Shadowbox proof = `examples/shadowbox.json`: parameters W, D, H, wall, foam_depth; centred box extrusion + top pocket cut extrude (`direction: negative`, `operation: cut`), **no shell feature** (a shell leaves floor = wall; the pocket cut gives floor = H − foam_depth, which is the shadowbox parameter that matters). | `solid.shell` (floor tied to wall thickness); a box-vs-box cut with `solid.box` primitives (needs targets; linear sketch extrude is the same analytic solid with 11 faces). | `solidcraft-cli eval`: volume **2,072,520 mm³** = 300·220·60 − 294·214·30, bbox `[-150,-110,0]..[150,110,60]`, 11 faces, `closed: true`. `--param W=350 mm --param foam_depth=20 mm`: **3,147,680 mm³**, bbox x ±175. STL via trimesh: watertight, `is_volume`, bounds match, volume matches to <0.01 %; cross-section areas 66,000 mm² below the floor (z 5, 29) and 3,084 mm² above it (z 31, 50), none at z 70. |
| D4 | Test hangs off `SOLIDCRAFT_CLI` env or PATH; in the check both are set; a missing CLI is an error, never a skip. | `pytest.skip` when absent (a skip is a pass that measured nothing). | 4 test functions pass in the devshell (`4 passed in 0.57s`) and in `checks.unit-solidcraft-shadowbox` (`4 passed in 0.51s`). |
| D5 | `networkx` added to `sporvaerk-dev-python` for trimesh's `section`; `solidcraft-cli` added to the devshell (`nix develop -c solidcraft-cli --version` reports 0.68.0). | hand-rolled triangle-plane cross-section code to avoid a dependency; `rtree` (only needed by `mesh.contains`, dropped in favour of cross-section areas). | `nix develop -c pytest -q tests/test_solidcraft_shadowbox.py` → 4 passed. |

## Measurements

- Tarball: `solidcraft-cli-0.68.0-linux-x86_64.tar.gz`, 159,898,762 bytes, `sha256
  84ed8fd2a6be37b5229dd54c8ce30a36759a6752ed6f496594a99c52fe27056c` (matches upstream
  `SHA256SUMS.txt`), binary 435,127,624 bytes.
- Source build attempt 1 (app+CLI, default jobs): 4,693-line log; OOM kill at 12.8 GiB; failed.
  Attempt 2 (CLI only, `CARGO_BUILD_JOBS=4`): reached `solidcore-cadir`/`solidcraft-smlib`,
  guest memory 15.2/15.9 GB, WSL stopped answering; terminated.
- MCP from Windows: `initialize` → protocol `2025-06-18`; `tools/list` → the 10 tools.
- `--allow-path` stderr: `files limited to ~/.local/share/solidcraft/recovery,
  /tmp/solidcraft-mcp-… , <allowed dir> and the folders of designs opened or saved here`;
  a nonexistent `--allow-path` prints `ignored: it doesn't exist`.

## Traps found

- flake-parts per-system modules get `inputs'` (system already resolved), not `inputs`; and
  `inputs'.solidcraft.packages.solidcraft` is the package, not `.packages.<system>.solidcraft`.
- trimesh `mesh.contains` needs `rtree` and `mesh.section` needs `networkx`; section loop
  winding is not stable (CW at z=5, CCW at z=29 in the same mesh), so areas must be computed
  from magnitudes (outer minus holes), not signed shoelace.

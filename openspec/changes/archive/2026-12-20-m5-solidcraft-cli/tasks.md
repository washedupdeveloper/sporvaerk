# Tasks — m5-solidcraft-cli

- [x] 1.1 Spec delta for the solidcraft capability (package/app, MCP stdio, headless shadowbox proof).
  prove: `nix run .#openspec -- validate m5-solidcraft-cli --strict`.
- [x] 1.2 `nix/solidcraft.nix`: pinned release tarball FOD, autoPatchelf, wrapper env; `packages.solidcraft-cli`, `apps.solidcraft-cli`; imported in `flake.nix`.
  prove: `nix build --no-link .#packages.x86_64-linux.solidcraft-cli && nix eval --raw .#apps.x86_64-linux.solidcraft-cli.program`.
- [x] 1.3 `tests/solidcraft_probe.py` + `checks.solidcraft-mcp` (version string, sandboxed MCP handshake and tool list).
  prove: `nix build --no-link -L .#checks.x86_64-linux.solidcraft-mcp`.
- [x] 1.4 `examples/shadowbox.json` + `tests/test_solidcraft_shadowbox.py` + `checks.unit-solidcraft-shadowbox` (watertight STL, bbox, analytic volume, cross-sections, `--param` re-run).
  prove: `nix build --no-link -L .#checks.x86_64-linux.unit-solidcraft-shadowbox`.
- [x] 1.5 `networkx` in `sporvaerk-dev-python`; `solidcraft-cli` in the devshell; `docs/usage-solidcraft.md`; `DECISIONS.md` row; change archived.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Package builds from the pinned tarball | `nix build --no-link .#packages.x86_64-linux.solidcraft-cli` | built; `auto-patchelf: 0 dependencies could not be satisfied` |
| Version is 0.68.0 | `$(...)/bin/solidcraft-cli --version` | `solidcraft-cli 0.68.0` |
| MCP handshake and default tool set in the sandbox | `nix build --no-link -L .#checks.x86_64-linux.solidcraft-mcp` | `SERVER: solidcraft 0.68.0 protocol=2025-06-18`, `TOOLS: 10` (find_commands, call_command, batch, run_script, inspect_design, measure, body_topology, screenshot, pending, skill_reference), `PASS mcp handshake and tool list` |
| MCP across the Windows/WSL boundary | `wsl.exe -d NixOS -- <cli> mcp --headless` with JSON-RPC on stdin | `initialize` result with capabilities; `tools/list` → the same 10 names; stderr lists the limited file scope |
| Shadowbox STL matches the parameters | `nix build --no-link -L .#checks.x86_64-linux.unit-solidcraft-shadowbox` | `4 passed in 0.51s` (watertight, bbox 300×220×60, volume 2,072,520 mm³, sections 66,000 / 3,084 mm², `--param` run 350 wide → 3,147,680 mm³) |
| Devshell runs the suite | `nix develop -c env PYTHONPATH=$PWD/src pytest -q tests/test_solidcraft_shadowbox.py` | `4 passed in 0.57s` |
| CLI evaluates the script as documented | `solidcraft-cli eval examples/shadowbox.json` | volume 2,072,520.0, bbox [-150,-110,0]..[150,110,60], 11 faces, closed |

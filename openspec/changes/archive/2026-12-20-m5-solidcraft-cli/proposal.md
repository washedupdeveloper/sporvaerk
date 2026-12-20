# M5 (part 1) — SolidCraft CLI packaged, MCP and headless shadowbox proven

## Why

SolidCraft is the CAD end of the pipeline (shadowboxes, custom bins, STEP/STL for the
printer). The flake needs a working headless `solidcraft-cli` at the pinned release, its MCP
server reachable over stdio, and a scripted proof that a commanded build exports a correct
mesh. The assistant-model benchmark is M5's second part and stays open (it needs a reachable
endpoint).

## What Changes

- `nix/solidcraft.nix` (imported by `flake.nix`): `packages.solidcraft-cli`,
  `apps.solidcraft-cli` from the official v0.68.0 CLI-only release tarball (fixed-output
  derivation, sha256 pinned to the release's `SHA256SUMS.txt`), wrapped with
  `DO_NOT_TRACK=1`, `SOLIDCRAFT_NO_TELEMETRY=1`, `SOLIDCRAFT_UPDATE_CHECK=0`.
- `tests/solidcraft_probe.py` and `checks.solidcraft-mcp`: `--version` is `solidcraft-cli
  0.68.0`; the sandboxed MCP handshake (`initialize`, `notifications/initialized`,
  `tools/list`) lists the default ten tools.
- `examples/shadowbox.json`: a parametric shadowbox enclosure script (W, D, H, wall,
  foam_depth) and `tests/test_solidcraft_shadowbox.py` + `checks.unit-solidcraft-shadowbox`
  (watertight STL, bbox = parameters, analytic volume, cross-sections, `--param` re-run).
- `nix/devtools.nix` adds `networkx` (trimesh sections); `nix/devshell.nix` puts
  `solidcraft-cli` on PATH and reports its version.
- `docs/usage-solidcraft.md`: CLI, script, MCP and the Hermes `mcp_servers` entry with the
  `--allow-path` scope; `DECISIONS.md` records why the release tarball replaces the source
  build.

## Out of scope

- The desktop GUI app (runs on Windows, per the standing boundary).
- `solidcraft-cli bench-assistant` (M5 part 2; needs a reachable OpenAI-compatible endpoint).
- Streaming HTTP MCP (`--http`) and bridged mode (`--connect`): stdio headless is what Hermes
  uses.

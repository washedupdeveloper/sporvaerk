# solidcraft Specification

## Purpose

SolidCraft v0.68.0 in the flake: the official CLI-only release as a pinned fixed-output
package, its stdio MCP server proven headless, and a parametric shadowbox script whose STL
export is checked against its parameters.

## Requirements

### Requirement: The flake packages the SolidCraft CLI at the pinned release

`packages.solidcraft-cli` MUST be the official SolidCraft v0.68.0 CLI-only release tarball as
a fixed-output derivation whose hash matches the release's `SHA256SUMS.txt`, with telemetry
and the update check switched off in its wrapper, and `apps.solidcraft-cli` MUST run it.

#### Scenario: The CLI reports its version

- **WHEN** `solidcraft-cli --version` is run from the built package
- **THEN** it prints `solidcraft-cli 0.68.0`

#### Scenario: The wrapper switches telemetry off

- **WHEN** the packaged launcher is inspected
- **THEN** it sets `DO_NOT_TRACK=1`, `SOLIDCRAFT_NO_TELEMETRY=1` and `SOLIDCRAFT_UPDATE_CHECK=0`

#### Scenario: The binary resolves on NixOS

- **WHEN** the package is built in the sandbox
- **THEN** `autoPatchelfHook` rewrites the ELF interpreter and provides `libgcc_s` with no
  unsatisfied dependency

### Requirement: SolidCraft's MCP server answers over stdio headless

`solidcraft-cli mcp --headless` MUST complete the MCP handshake on stdio (JSON-RPC 2.0, one
message per line) and list its default tool set, and the file tools MUST be limited to the
default folders plus each `--allow-path` given.

#### Scenario: Sandboxed handshake and tool list

- **WHEN** the probe sends `initialize`, `notifications/initialized` and `tools/list` to the
  packaged CLI in the build sandbox
- **THEN** the server is `solidcraft 0.68.0`, protocol `2025-06-18`, and the list includes
  `find_commands`, `call_command`, `batch`, `measure`, `inspect_design` (ten tools in all)

#### Scenario: Allow-path scope is reported

- **WHEN** the server starts with `--allow-path DIR` where DIR exists, or where it does not
- **THEN** the existing DIR joins the allowed scope on stderr, and a missing DIR is ignored
  with a message naming it

### Requirement: A headless SolidCraft script builds a parametric shadowbox

`examples/shadowbox.json` MUST build a shadowbox enclosure from parameters `W`, `D`, `H`,
`wall` and `foam_depth` (box `W×D×H` with a top pocket `(W−2·wall)×(D−2·wall)` cut
`foam_depth` deep) with `solidcraft-cli run`, exporting a mesh whose geometry matches the
parameters, and `--param` MUST drive the export.

#### Scenario: The default export is a watertight solid with the parameter dimensions

- **WHEN** `solidcraft-cli run examples/shadowbox.json --out shadowbox.stl` is run
- **THEN** the STL is watertight with one body, bounds 300 × 220 × 60 mm on z = 0, and volume
  2,072,520 mm³ (300·220·60 − 294·214·30)

#### Scenario: Material lies below the pocket floor and only the wall above it

- **WHEN** the mesh is cross-sectioned at z = 5, 29, 31 and 50 mm
- **THEN** the section area is 66,000 mm² below the floor and 3,084 mm² (the 3 mm wall ring)
  above it

#### Scenario: Parameters drive the export

- **WHEN** the script runs with `--param W=350 mm --param foam_depth=20 mm`
- **THEN** the mesh is 350 × 220 × 60 mm and its volume is 3,147,680 mm³

#### Scenario: eval agrees with the mesh

- **WHEN** `solidcraft-cli eval examples/shadowbox.json` is run
- **THEN** the single body is closed with 11 faces, volume 2,072,520 mm³ and bbox
  [-150,-110,0]..[150,110,60], matching the exported STL

### Requirement: The SolidCraft assistant model is recorded and smoke-tested

The repository MUST record which model drives SolidCraft's assistant and which orchestrates
it, the Surplus endpoint and model ids they use, and the evidence for the choice, and the
assistant model MUST answer a request with a native tool call through Surplus.

#### Scenario: The two roles are documented

- **WHEN** `docs/usage-solidcraft.md` is read
- **THEN** it names `deepseek-v4.1-flash-1214` as the orchestrator (Hermes, MCP client) and
  `deepseek-v4.1-flash-1017` as the SolidCraft assistant, with the endpoint
  `https://api.surplusintelligence.ai/v1` and the model ids

#### Scenario: The decision row carries the evidence

- **WHEN** `DECISIONS.md` is read
- **THEN** O8 is resolved with the CAD bench result (11/11 v1, 12/12 v2), the dated Surplus
  realised price and the key smoke-test result, and no bench-assistant comparison is claimed

#### Scenario: The assistant model answers with a native tool call

- **WHEN** a chat completion is sent to Surplus for `deepseek-v4.1-flash-1017` with a tool
  definition and `tool_choice: auto`
- **THEN** the response has `finish_reason: tool_calls` with the tool's arguments

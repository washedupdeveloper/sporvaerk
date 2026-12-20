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

### Requirement: A keyed benchmark endpoint runs through the loopback auth proxy

`scripts/auth-proxy.py` MUST forward OpenAI-compatible requests on loopback to an upstream,
injecting `Authorization: Bearer <key>` read from an environment variable or a dotenv file,
streaming the response, binding loopback only, and never writing the key to its output.

#### Scenario: The bearer header is injected and a client-sent one is replaced

- **WHEN** a POST to `/v1/chat/completions` arrives at the proxy with a wrong `Authorization`
  header and the proxy was started with key `K`
- **THEN** the upstream receives `Authorization: Bearer K`, the same path (no doubled `/v1`)
  and a byte-identical body

#### Scenario: An SSE response streams back intact

- **WHEN** the upstream answers an event stream in chunks
- **THEN** the client receives the events in order

#### Scenario: The key can come from a dotenv file and is never logged

- **WHEN** the key variable is absent from the environment and present in `--env-file`
- **THEN** the proxy uses it; with no key anywhere it exits non-zero; the key string does not
  appear in the proxy's stderr

### Requirement: The v1 assistant benchmark runs on the pinned release

The documented procedure (desktop app started with `--control <PORT>`, `bench-assistant` from
the matching `solidcraft-cli` against the proxy, `--timeout-s`) MUST pass the eleven v1 tasks
on SolidCraft 0.68.0 for `deepseek-v4.1-flash-1017`, and the documentation MUST record what a
key's minimum-discount floor does to another model's run.

#### Scenario: 1017 scores 11/11 on 0.68.0

- **WHEN** `bench-assistant` runs the v1 test with `deepseek-v4.1-flash-1017` against the
  0.68.0 app through the proxy
- **THEN** the summary is `11/11 passed` and the task times total about 304 s

#### Scenario: A discount-floor refusal is not reported as a model failure

- **WHEN** the key's minimum-discount floor excludes `deepseek-v4.1-flash-1214`
- **THEN** every task fails in 1–2 s with `HTTP 503 minimum_discount_supply_cooldown`, the
  result is recorded as a key-floor refusal (not a model score), and the docs say to lower the
  key's floor at or below the model's best live offer to measure it

### Requirement: Both flash snapshots pass the v1 assistant test at the CAD key's floor

With the CAD key's minimum-discount floor at 65 % and the SolidCraft 0.68.0 app running a
control channel, the documented proxy run of `bench-assistant` MUST pass the eleven v1 tasks
for both `deepseek-v4.1-flash-1017` and `deepseek-v4.1-flash-1214`, and the documentation MUST
record both rows at that floor together with the earlier 70 %-floor refusal as a property of
the key.

#### Scenario: 1214 scores 11/11 at the 65 % floor

- **WHEN** `bench-assistant` runs the v1 test for `deepseek-v4.1-flash-1214` through the
  proxy on the CAD key at 65 %
- **THEN** the summary is `11/11 passed` and the task times total about 117 s

#### Scenario: 1017 scores 11/11 at the same floor

- **WHEN** the same run is repeated for `deepseek-v4.1-flash-1017`
- **THEN** the summary is `11/11 passed` and the task times total about 284 s

#### Scenario: The floor change altered eligibility, not scores

- **WHEN** the docs are compared across the floor change
- **THEN** 1017 shows 11/11 at both 70 % (304 s) and 65 % (284 s), and 1214 shows 0/11 at
  70 % (`HTTP 503 minimum_discount_supply_cooldown`) and 11/11 at 65 %

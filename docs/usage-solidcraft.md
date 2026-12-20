# SolidCraft CLI (headless CAD + MCP)

SolidCraft is a parametric 3D CAD app and its command-line twin. The flake packages the
**CLI only**: `packages.solidcraft-cli` / `apps.solidcraft-cli`, version **0.68.0**.

```bash
nix run .#solidcraft-cli -- --version    # solidcraft-cli 0.68.0
nix run .#solidcraft-cli -- --help
nix develop                              # solidcraft-cli is on PATH in the devshell
```

The desktop app is not packaged here (it runs on Windows, see `MILESTONES.md`); the CLI is the
whole headless surface: `run`, `eval`, `exec`, `commands`, `snapshot`, `render`, `export`,
`skill`, `mcp`.

## What is packaged, and why

The official **CLI-only release tarball** of tag `v0.68.0`
(`solidcraft-cli-0.68.0-linux-x86_64.tar.gz`) as a fixed-output derivation; the hash in
`nix/solidcraft.nix` is the one published in the release's `SHA256SUMS.txt`
(`sha256-hO2P0qa+N7UindVMjOMKNnWaZ1Ltb0lllKmcUv4nBWw=`).

Building from the tagged upstream flake (`github:tangency-labs/solidcraft/v0.68.0`, rev
`97d97b0`) was tried and failed on this machine: `rustPlatform.buildRustPackage` was
OOM-killed by the kernel at 12.8 GiB RSS of one `rustc` (the desktop app crate), and a
CLI-only build with `CARGO_BUILD_JOBS=4` still brought the 16 GB WSL guest to a standstill.
The tarball is the same tag's artifact built by upstream CI. See
`openspec/changes/archive/*-m5-solidcraft-cli/design.md` for the measurements.

The binary links only `libc`, `libm` and `libgcc_s`; `autoPatchelfHook` sets its ELF
interpreter and rpath from nixpkgs. The wrapper sets `DO_NOT_TRACK=1`,
`SOLIDCRAFT_NO_TELEMETRY=1` and `SOLIDCRAFT_UPDATE_CHECK=0` so a sandboxed run never waits on
a connection it cannot make.

## Headless modelling: `examples/shadowbox.json`

A parametric shadowbox enclosure script: a solid box `W × D × H` with a top pocket
`(W − 2·wall) × (D − 2·wall)` cut `foam_depth` deep (floor = `H − foam_depth`). Parameters
`W 300`, `D 220`, `H 60`, `wall 3`, `foam_depth 30` (mm).

```bash
solidcraft-cli eval examples/shadowbox.json        # measure, write nothing
solidcraft-cli run examples/shadowbox.json --out shadowbox.stl --out shadowbox.step --save shadowbox.sc
solidcraft-cli run examples/shadowbox.json --param "W=350 mm" --param "foam_depth=20 mm" --out wide.stl
```

Measured: volume `2,072,520 mm³` (= `300·220·60 − 294·214·30`), bbox `[-150,-110,0]..[150,110,60]`,
11 faces, closed. The `--param` run: `3,147,680 mm³`, bbox `[-175,-110,0]..[175,110,60]`.
`tests/test_solidcraft_shadowbox.py` re-runs both and checks the STL with trimesh (watertight,
bounding box = parameters, analytic volume, cross-section areas below/above the pocket floor).

## MCP server

MCP is built into the CLI and speaks JSON-RPC 2.0 on stdio:

```bash
solidcraft-cli mcp --headless                       # in-process design session, no GUI
solidcraft-cli mcp --headless --allow-path DIR      # add one folder the file tools may touch
```

Default tools (10): `find_commands`, `call_command`, `batch`, `run_script`, `inspect_design`,
`measure`, `body_topology`, `screenshot`, `pending`, `skill_reference`. `batch`/`call_command`
run engine commands (`solid.box`, `sketch.create`, …); `skill_reference` serves the guides
(`solidcraft-cli skill` prints them from a shell). `checks.solidcraft-mcp` runs the handshake
and tool list in the sandbox (`tests/solidcraft_probe.py`).

### Hermes entry

Hermes runs on Windows while the CLI is the Linux package, so the stdio server is started
through `wsl.exe`. Put this in `config.yaml` (the path is the one
`nix build --no-link --print-out-paths .#solidcraft-cli` prints; it is GC-able, so re-resolve
it after a collect-garbage, or use `nix run <flake>#solidcraft-cli --`):

```yaml
mcp_servers:
  solidcraft:
    command: wsl.exe
    args:
      - -d
      - NixOS
      - --
      - /nix/store/...-solidcraft-cli-0.68.0/bin/solidcraft-cli
      - mcp
      - --headless
      - --allow-path
      - /home/nixolotl/projects/sporvaerk/examples
```

Verified from the Windows side: `wsl.exe -d NixOS -- solidcraft-cli mcp --headless` completes
the `initialize` handshake (protocol `2025-06-18`, server `solidcraft 0.68.0`) and
`tools/list` returns the ten tools above.

### File scope (`--allow-path`)

By default the MCP file tools may read and write only the recovery folder
(`~/.local/share/solidcraft/recovery`), the server's temp folder
(`/tmp/solidcraft-mcp-…`) and the folders of designs opened or saved in the session. Each
`--allow-path DIR` adds one existing directory (a missing one is ignored with a message on
stderr, which also lists the final scope); `--require-allow-path` refuses designs outside
those; `--allow-any-path` lifts the limit. Keep the scope to the folder holding the designs,
not the home directory.

Other modes: `--connect 127.0.0.1:27878` bridges to a running desktop app's control channel
(off by default); `--http 127.0.0.1:PORT` serves Streamable HTTP with a mandatory bearer token
(loopback only).

## Assistant model (chosen: `deepseek-v4.1-flash-1017` on Surplus)

Two models, two jobs (owner's decision, `DECISIONS.md` O8):

| Role | Model | Where it is configured |
| --- | --- | --- |
| Orchestrator (instructions, review, tool calls into `solidcraft-cli mcp`) | `deepseek-v4.1-flash-1214` | Hermes (this session already runs it) |
| SolidCraft assistant (builds and edits the design) | `deepseek-v4.1-flash-1017` | Surplus OpenAI-compatible endpoint `https://api.surplusintelligence.ai/v1`, key in the OS keychain; SolidCraft Preferences › Assistant › OpenAI-compatible endpoint, model id `deepseek-v4.1-flash-1017` |

Why 1017: SolidCraft's own CAD bench (#4851) scores it 11/11 v1 and **12/12 v2** on both
0.58.0 and 0.60.1 — the only clean sweep besides `qwen4-max` (8× the cost). Surplus book
(2026-12-20): list $0.15 / $0.70, 7-day realised **$0.0345 / $0.161** per M (77% off), best
live $0.0075 / $0.035, 7.1M requests/24h. Smoke-tested with the configured key: `200`, and a
tool probe returned a native `tool_call` (`finish_reason: tool_calls`) — SolidCraft requires
native tool calling. Sampling from the model card: `temperature 1.0`, `top_p 0.95`,
`top_k 64`; keep reasoning effort at `high`/`xhigh` for modelling tasks and raise
`max_tokens` — a small cap is spent on reasoning first (`finish: length`, empty content).

## Assistant benchmark (`bench-assistant`, v1) — measured on 0.68.0

`bench-assistant` drives a **running desktop app** over its control channel; it cannot run
against the headless CLI. Each task replaces the open design, so save work first.

```bash
solidcraft.exe --control 9271     # the flag opens the channel; files in %LOCALAPPDATA%\SolidCraft\control\
```

The benchmark's agent is created **keyless**: the control method `ui.agent_chat` with
`add_agent` forces `key = false`, and the API client reads a key only from the OS keychain
by agent id (an endpoint added in the UI is `api-1`; the bench agent is `bench`). A hosted
endpoint therefore needs the loopback proxy in `scripts/auth-proxy.py`, which forwards to
the upstream and injects `Authorization: Bearer <key>` (it streams SSE and logs no secret):

```bash
nix shell nixpkgs#python3 -c python3 scripts/auth-proxy.py \
  --upstream https://api.surplusintelligence.ai \
  --key-env SURPLUS_CAD_API_KEY --env-file <dotenv file> --port 8787 &

solidcraft-cli bench-assistant --connect 127.0.0.1:9271 \
  --token "$(tr -d '\r\n' < .../control/9271.token)" \
  --base-url http://127.0.0.1:8787/v1 --model deepseek-v4.1-flash-1017 \
  --timeout-s 600 --json results.json --markdown results.md
```

The Windows app reaches WSL loopback because `.wslconfig` sets `networkingMode=mirrored`.
`checks.unit-auth-proxy` proves the proxy against a stub upstream (header replaced, path and
body forwarded, SSE intact, no key in the log, refuses to start without a key).

Measured 2026-12-20 on SolidCraft 0.68.0, 11 tasks v1, one run each, CAD-only Surplus key
at its **65 % minimum-discount floor** (the key started at 70 %, which refused 1214 — see
below):

| model | pass | total task time | per task | notes |
| --- | --- | --- | --- | --- |
| `deepseek-v4.1-flash-1017` | **11/11** | 284 s | 9–48 s | an earlier run at the 70 % floor also scored 11/11 in 304 s |
| `deepseek-v4.1-flash-1214` | **11/11** | 117 s | 2–22 s | 2.4× faster than 1017 on the same floor |

At the original **70 % minimum-discount floor** the 1214 run failed every task in 1–2 s with
`HTTP 503 minimum_discount_supply_cooldown`: "N seller(s) meeting your minimum 70% estimated
discount for 'deepseek-v4.1-flash-1214' are temporarily unavailable … the floor was not
lowered". That is the key's floor, not the model: the Hermes key (no such floor) got 200 on
1214, and after lowering the CAD key's limit to 65 % both models pass. A discount-floor
refusal is deterministic while it lasts — lower the key's floor at or below the model's best
live offer (market page at the time: top offer 92 % off, median live 44 %, 7-day realised
65.3 %) rather than retrying.

On v1 the two snapshots tie at 11/11 and 1214 is the faster one. The assistant stays on
1017 per O8 because #4851 recorded 1017 at **12/12 on the v2 test** (the v1 bench here
cannot run v2); switching to 1214 would need 1214's v2 score.

## Notes

- `bench-assistant` needs the running desktop app's control channel
  (`--connect 127.0.0.1:PORT`), a `--base-url` and a `--model`.
- `--param NAME=EXPR` on a script replays every step with the new value, so a pick written as
  plain coordinates (e.g. a fillet edge pick) no longer lies on its edge and the step fails;
  use the `--param` values to keep picks plain numbers or edit the script.
- Export format follows the file extension: `.step`, `.stl`, `.3mf`, `.obj`, `.iges`, `.dxf`.
- The CLI never opens a window and needs no GPU for the modelling/export path used here.

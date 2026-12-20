# Running Tracefinity with sporvaerk

Tracefinity turns a top-down photo of tools on calibration paper into traced outlines, a tool
library, and Gridfinity bins. This flake builds it from source at tag `0.12.0` and runs it on
loopback from the WSL2 NixOS guest.

## Start it

```bash
nix run .#tracefinity -- --data-dir ~/sporvaerk-data --port 3000
```

The launcher prints `serving http://127.0.0.1:3000` when nginx is listening. Open that URL from
Windows (WSL2 forwards loopback): the first visit offers first-run setup to create the admin
account. State goes to `--data-dir` (default `${XDG_DATA_HOME:-~/.local/share}/sporvaerk`):

```
storage/   tool library, sessions, accounts, exports (JSON; no database)
.u2net/    model weights seeded from the pinned derivations (u2netp, isnet, birefnet-lite)
numba/     numba cache
home/      HOME for the processes
app/       writable copy of the Next.js server
nginx/     generated config and temp directories
```

`--help` prints usage and touches nothing. Ctrl-C stops all three processes (uvicorn on
127.0.0.1:8000, Next on 127.0.0.1:3001, nginx on `--port`).

## Tracers

The packaged tracer set is `isnet` (default, ~0.8 s, ~2 GB RAM) and `birefnet-lite` (~3.6 s,
~13 GB RAM, better on shiny metal). Both run on CPU with ONNX Runtime — upstream supports only
CPU or CUDA, and the RX 9070 XT has no CUDA path here. `inspyrenet` is not packaged (it needs
torch and `transparent-background`, neither in this closure). Remote tracers (Gemini, fal,
Replicate) are not configured; no API keys are read.

Model weights are fixed-output derivations, so the first trace needs no network. The pin is
checked against upstream's md5 table in `nix/tracefinity.nix`.

## Finger slots (stadium)

The tool editor's cutout menu has **Stadium slot (finger)** — the capsule finger pocket
tooltrace draws (a tube with rounded ends), added as a local patch on the 0.12.0 tag
(`patches/tracefinity-stadium-finger-slot.patch`, see
`docs/research/tooltrace-vs-tracefinity.md`). It creates a 40 x 20 mm capsule by default;
drag a corner to change its length and diameter, use the rotation handle, and it is cut
through the pocket depth like the rectangle finger holes (chamfer respected). `width` is the
overall length, `height` the diameter of the rounded ends.

## As a systemd service (phoenix)

The flake exports `nixosModules.tracefinity` (M7b). Phoenix carries the repository as a pinned
input (`github:washedupdeveloper/sporvaerk?ref=main`, `nixpkgs` followed) and enables the
option on `workstation`:

```nix
services.sporvaerk.tracefinity.enable = true;  # port = 3000 by default
```

The unit `sporvaerk-tracefinity` runs as a dynamic user, keeps its state in
`/var/lib/tracefinity` (`StateDirectory=tracefinity`, where the launcher seeds the pinned model
weights on start), starts after `network.target`, and counts as started only when
`GET /health` answers 200 on `http://127.0.0.1:3000/health` (`ExecStartPost` polls for up to
120 s). Check it with:

```sh
systemctl is-active sporvaerk-tracefinity
curl -s http://127.0.0.1:3000/api/auth/status
```

The service's data dir differs from `nix run`'s default (`~/.local/share/sporvaerk`): a system
unit writes to the state directory systemd owns, not into a home directory.

## Verify it yourself

```bash
nix build .#checks.x86_64-linux.e2e-tracefinity -L   # boots, traces the fixture, saves, bins, stops
nix run .#tracefinity -- --help                      # usage, exit 0, nothing started
nix flake check --keep-going                          # the gate
```

The e2e check runs in the Nix sandbox with no network: it starts the launcher on a fresh state
dir, sets up an admin, uploads `tests/fixtures/a4-tool.jpg`, sets the paper corners, traces
with `isnet`, saves the tool, generates a bin, asserts the STL is watertight, refuses
`inspyrenet`, and asserts that SIGTERM to the launcher leaves no process behind.

## Back up and restore

Stop the launcher, copy `storage/` from the data dir. Restoring is copying it back. Editing
the JSON files while the service runs is overwritten by the in-memory stores.

## Notes

- **Tool names are manual (owner decision 2026-12-20).** `TOOL_LABEL_PROVIDER` stays `none`:
  traced polygons keep the generic `tool 1`, `tool 2` labels; rename them in the Tool editor
  before saving, or ask Hermes to name them from the photo. Upstream's optional automatic
  naming needs an external vision-LLM endpoint (Ollama `qwen3-vl:4b` or an OpenRouter-style
  API); it is not wired here — see `docs/usage-llm.md` for the measured spare.
- The bundled ONNX models (`isnet-general-use`, `birefnet-general-lite`, `u2netp` for paper
  corners) only draw masks; they cannot name anything.
- Upstream's UI pulls a Google Fonts stylesheet at page load; it falls back offline and no
  other non-model network request exists.
- Exports (STL/3MF) are pruned after 24 h by default (`STL_RETENTION_HOURS=0` keeps them).

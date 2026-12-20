# Choose the SolidCraft assistant model: deepseek-v4.1-flash-1017 (orchestrator 1214)

## Why

M5's last open item (O8): which model drives SolidCraft's assistant. The flake, the CLI,
the MCP server and the shadowbox proof are done; the remaining question was whether to buy a
more capable model (GLM 5.4, qwen4-max, Claude, GPT-6 Astra) or stay on the DeepSeek flash
line. The owner's call: stay on DeepSeek. 1214 orchestrates the instructions, 1017 performs
the CAD operations. No bench-assistant run and no further model spend.

## What Changes

- `DECISIONS.md` O8 resolved with the evidence and the price snapshot; `MILESTONES.md` M5
  marked done.
- `docs/usage-solidcraft.md` gains "Assistant model": the two roles, the Surplus endpoint and
  model ids, the sampling settings, the `max_tokens` caveat, and why 1017 (12/12 v2 bench,
  native tool calls, realised $0.0345 / $0.161 per M).

## Out of scope

- `bench-assistant` against Surplus (needs the running desktop app's control channel; O8 was
  settled on #4851's recorded runs plus a live smoke test).
- Any further model purchase (GLM 5.4, qwen4-max, Claude, GPT-6 Astra priced and declined).
- M6 (local model for Tracefinity naming) — unchanged.

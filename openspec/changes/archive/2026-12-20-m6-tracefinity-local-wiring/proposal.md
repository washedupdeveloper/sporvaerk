# Wire Tracefinity naming to the local endpoint (`tracefinity-local`) and settle the LLM folder

## Why

The M6 endpoint runs on the Windows host from `C:\Users\Storm\llm cpp tracefinity\` (the
owner's folder name; moved out of the pruned scratch dir, hashes re-verified). Tracefinity
naming still needed four hand-exported variables to use it; the M6 deliverable was to wire
that into the launcher.

## What Changes

- `nix/tracefinity.nix`: `packages.tracefinity-local` / `apps.tracefinity-local` — a
  `writeShellApplication` that sets the naming env defaults (`TOOL_LABEL_PROVIDER=openrouter`,
  `OPENROUTER_API_KEY` local dummy, `OPENROUTER_URL=http://127.0.0.1:8090/v1/chat/completions`,
  `OPENROUTER_LABEL_MODEL=models/Qwen3VL-4B-Instruct-Q4_K_M.gguf`), respects any variable
  already set, has `--print-naming-env` (prints the four values without booting), and execs
  the Tracefinity launcher with all arguments.
- `checks.tracefinity-local-surface`: asserts the defaults and an override.
- `docs/usage-llm.md`: the LLM folder (`C:\Users\Storm\llm cpp tracefinity\`, layout,
  `start-llama-server.cmd`, hashes incl. the ROCm zip), and the `tracefinity-local` usage.

## Out of scope

- No change to `nix run .#tracefinity` or the e2e check (they keep the plain launcher).

## Measured

`tracefinity-local --print-naming-env` prints the four defaults; a live trace of the fixture
through `tracefinity-local --data-dir … --port 3906` saved the tool as `t-shaped tool`.

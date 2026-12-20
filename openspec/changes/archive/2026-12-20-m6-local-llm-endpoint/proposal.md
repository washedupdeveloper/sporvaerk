# M6 — local LLM endpoint routed to the Windows host

## Why

M6 asks for one local OpenAI-compatible endpoint on the RX 9070 XT for Tracefinity tool
naming and SolidCraft. Route A (WSL: librocdxg + llama-cpp-rocm/Vulkan) is blocked on this
host: no `/dev/kfd`, `vulkaninfo` finds no driver, and `librocdxg` is not in nixpkgs. Route
B — llama.cpp's Windows Vulkan build on the host, reached from WSL over mirrored loopback —
works and was measured.

## What Changes

- `nix/llm.nix` (imported by `flake.nix`): `packages.llm-check` / `apps.llm-check` — probes
  `/v1/models` on a URL (default `http://127.0.0.1:8090`) and prints the env lines for
  Tracefinity naming and SolidCraft; `checks.llm-check-offline` proves it fails fast with its
  message when nothing answers.
- `docs/usage-llm.md`: the Route B procedure (release zip + Qwen3-VL-4B GGUF + mmproj,
  `llama-server` flags), the measured `llama-bench` table, the Tracefinity naming env
  (openrouter provider → `OPENROUTER_URL`, because llama-server has no `/api/chat`), the
  SolidCraft endpoint line, and why Route A is not taken.
- `DECISIONS.md` O7 resolved; `MILESTONES.md` M6 status.

## Measured (2026-12-20, b13547, f8de65784)

| backend | pp512 (t/s) | tg128 (t/s) |
| --- | --- | --- |
| Vulkan, RX 9070 XT | 7438.50 ± 146.34 | 194.26 ± 0.29 |
| CPU, 12 threads | 426.69 ± 5.34 | 23.69 ± 0.07 |

`curl http://127.0.0.1:8090/v1/models` from WSL → 200 (id `models/Qwen3VL-4B-Instruct-Q4_K_M.gguf`,
capabilities completion+multimodal); vision probe of the fixture photo → `{"name":"hammer"}`;
one Tracefinity trace with naming on → saved tool name `t-shaped tool`.

## Out of scope

- `services.ollama` for phoenix (Route B server is a Windows binary, not Nix-managed).
- A local SolidCraft assistant benchmark (needs a model that passes `bench-assistant`;
  the 4B vision model is the naming model).

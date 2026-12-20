# Design — m6-local-llm-endpoint

## Decisions

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| D1 | Route B: llama.cpp `llama-server` for Windows (Vulkan) on the host, WSL reaches it at `127.0.0.1:8090` (mirrored loopback). | Route A in WSL: `/dev/kfd` absent, `vulkaninfo` → `vkCreateInstance: Found no drivers!`, `librocdxg`/`librocdxg` not nixpkgs attributes, NixOS-WSL #655 open. | Host Vulkan device 0 = AMD Radeon RX 9070 XT, fp16/bf16/int dot/KHR_coopmat_m1; `curl http://127.0.0.1:8090/v1/models` from WSL 200. |
| D2 | Model for naming: `Qwen3-VL-4B-Instruct` Q4_K_M + mmproj Q8_0 — Tracefinity's default naming model family is `qwen3-vl:4b` and naming sends crops as images. | A text-only 7–9B (no image input → naming cannot work); a 12–14B vision model (slower, no measured benefit for a 512 px crop). | Vision probe on the fixture: `{"name":"hammer"}`; through Tracefinity, the saved tool name is `t-shaped tool`. |
| D3 | Tracefinity naming goes through its `openrouter` provider pointed at `OPENROUTER_URL=http://127.0.0.1:8090/v1/chat/completions` with a dummy key. | `TOOL_LABEL_PROVIDER=ollama`: it posts to Ollama's `/api/chat`, which llama-server answers 404 (measured `/api/chat` and `/api/tags` both 404). | Live run: TRACEFINITY naming saved `t-shaped tool` (no generic `tool 1`), launcher inherited the exported env. |
| D4 | The flake carries only the client probe (`llm-check`), not the server: llama.cpp Windows binaries + GGUF stay outside Nix. | Packaging llama.cpp/gguf in the flake (the server runs on Windows by design; O7/O4 rules: Windows hosts what cannot run in the guest). | `llm-check-offline` check: without an endpoint it prints `GET … -> 000`, the "no endpoint" line, exits non-zero. |

## Measurements

- `llama-bench` (Qwen3VL-4B-Instruct-Q4_K_M.gguf, 2.32 GiB, build f8de65784 b13547):
  Vulkan `-ngl 999`: pp512 7438.50 ± 146.34 t/s, tg128 194.26 ± 0.29 t/s.
  CPU build, 12 threads: pp512 426.69 ± 5.34 t/s, tg128 23.69 ± 0.07 t/s.
- `/v1/models` (WSL curl): 200, id `models/Qwen3VL-4B-Instruct-Q4_K_M.gguf`, capabilities
  `["completion","multimodal"]`.
- Vision chat completion (fixture photo, 2162 prompt tokens, 6 completion tokens):
  `{"name":"hammer"}`.
- Tracefinity (isnet trace of a4-tool.jpg, polygon 99 points, naming via llama-server):
  label `t-shaped tool`, saved tool name `t-shaped tool`.
- `/api/tags` and `/api/chat` on llama-server: 404 File Not Found (not Ollama-API compatible).

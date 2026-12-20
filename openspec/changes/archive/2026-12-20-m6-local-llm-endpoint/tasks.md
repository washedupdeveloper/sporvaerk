# Tasks — m6-local-llm-endpoint

- [x] 1.1 Spec delta (new capability `local-llm`): endpoint reachable from WSL, the probe, naming through the endpoint.
  prove: `nix run .#openspec -- validate m6-local-llm-endpoint --strict`.
- [x] 1.2 Route decision measured: Route A blocked (no `/dev/kfd`, no Vulkan driver, no librocdxg in nixpkgs); Route B Vulkan on the host sees the RX 9070 XT.
  prove: `vulkaninfo --summary` in WSL ("Found no drivers!"); `llama-bench` device list shows `AMD Radeon RX 9070 XT`.
- [x] 1.3 Throughput table GPU vs CPU for the same GGUF.
  prove: `llama-bench -p 512 -n 128 -ngl 999` (Vulkan) vs `llama-bench` (cpu build): 7438.50 / 194.26 vs 426.69 / 23.69 t/s.
- [x] 1.4 `packages.llm-check` + `checks.llm-check-offline`; `docs/usage-llm.md`; `DECISIONS.md` O7; `MILESTONES.md` M6.
  prove: `nix build --no-link -L .#checks.x86_64-linux.llm-check-offline`; `nix flake check --keep-going`.
- [x] 1.5 One Tracefinity trace produces a model-suggested tool name.
  prove: `naming-live.py` against the launcher with `TOOL_LABEL_PROVIDER=openrouter`: saved tool name `t-shaped tool`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Host Vulkan sees the card | `llama-bench.exe` startup | `ggml_vulkan: 0 = AMD Radeon RX 9070 XT (AMD proprietary driver) | … | matrix cores: KHR_coopmat_m1` |
| GPU vs CPU throughput | `llama-bench -p 512 -n 128 -r 2 -o md` | Vulkan 7438.50 ± 146.34 pp512, 194.26 ± 0.29 tg128; CPU 426.69 ± 5.34, 23.69 ± 0.07 |
| Endpoint answers from WSL | `curl http://127.0.0.1:8090/v1/models` | 200, model id `models/Qwen3VL-4B-Instruct-Q4_K_M.gguf`, multimodal |
| Tracefinity naming through it | `TOOL_LABEL_PROVIDER=openrouter OPENROUTER_URL=http://127.0.0.1:8090/v1/chat/completions OPENROUTER_LABEL_MODEL=models/Qwen3VL-4B-Instruct-Q4_K_M.gguf` + one trace | polygon label `t-shaped tool`, saved tool `t-shaped tool` |
| Ollama API not served | `curl /api/tags`, `curl /api/chat` | 404 both |
| Probe fails fast offline | `nix build .#checks.x86_64-linux.llm-check-offline` | prints `GET http://127.0.0.1:1/v1/models -> 000` and the no-endpoint line, exits 1 |

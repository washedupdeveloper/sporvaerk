# Tasks — m6-tracefinity-local-wiring

- [x] 1.1 Spec delta: `tracefinity-local` wrapper contract and the live naming scenario.
  prove: `nix run .#openspec -- validate m6-tracefinity-local-wiring --strict`.
- [x] 1.2 `packages.tracefinity-local` / `apps.tracefinity-local` + `checks.tracefinity-local-surface`.
  prove: `nix build --no-link -L .#checks.x86_64-linux.tracefinity-local-surface`.
- [x] 1.3 Move the LLM files to `C:\Users\Storm\llm cpp tracefinity\`, re-verify hashes, restart llama-server from there, `/v1/models` 200 from WSL.
  prove: `sha256sum` matches the recorded hashes; `nix run .#llm-check -- http://127.0.0.1:8090` → 200.
- [x] 1.4 Live trace through the wrapper names the tool.
  prove: `tracefinity-local --data-dir … --port 3906` + one fixture trace → saved tool `t-shaped tool`.
- [x] 1.5 Docs (`docs/usage-llm.md`), change archived, gate.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Defaults printed, overrides respected | `tracefinity-local --print-naming-env` | `TOOL_LABEL_PROVIDER=openrouter`, `OPENROUTER_URL=http://127.0.0.1:8090/v1/chat/completions`, `OPENROUTER_LABEL_MODEL=models/Qwen3VL-4B-Instruct-Q4_K_M.gguf`, key set (20 chars) |
| Sandbox check | `nix build .#checks.x86_64-linux.tracefinity-local-surface` | built (defaults + override grep) |
| Moved files intact | `sha256sum /mnt/c/Users/Storm/llm cpp tracefinity/models/*.gguf …/downloads/*.zip` | matches recorded hashes (models, vulkan, cpu; rocm hash now recorded) |
| Endpoint from the new path | `nix run .#llm-check -- http://127.0.0.1:8090` | `GET … -> 200`, `models/Qwen3VL-4B-Instruct-Q4_K_M.gguf  text,image,video` |
| Naming through the wrapper | `tracefinity-local --data-dir … --port 3906` + fixture trace | polygon label `t-shaped tool`; saved tool `t-shaped tool` |

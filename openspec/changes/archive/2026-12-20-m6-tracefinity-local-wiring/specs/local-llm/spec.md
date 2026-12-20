## ADDED Requirements

### Requirement: Tracefinity runs with local naming through the `tracefinity-local` wrapper

The flake MUST provide `packages.tracefinity-local` / `apps.tracefinity-local`: a wrapper
around the Tracefinity launcher that sets the tool-naming environment to the local
llama-server (openrouter provider, loopback URL, the model id, a dummy key), keeps any
variable already set in the environment, prints those values with `--print-naming-env`
without booting, and passes every argument to the launcher unchanged.

#### Scenario: Defaults are set and overrides win

- **WHEN** `tracefinity-local --print-naming-env` runs, and again with
  `TOOL_LABEL_PROVIDER=none OPENROUTER_URL=http://127.0.0.1:9999/v1/chat/completions`
- **THEN** the first prints `TOOL_LABEL_PROVIDER=openrouter`, the loopback chat-completions
  URL, `OPENROUTER_LABEL_MODEL=models/Qwen3VL-4B-Instruct-Q4_K_M.gguf` and a set key; the
  second prints the overridden provider and URL

#### Scenario: A trace through the wrapper names the tool

- **WHEN** the launcher is started as `tracefinity-local --data-dir DIR --port PORT` while the
  local llama-server answers, the fixture photo is traced with isnet and the tool saved
- **THEN** the polygon label and the saved tool name are `t-shaped tool`

### Requirement: The local LLM files live on the host and are documented

`docs/usage-llm.md` MUST name the folder the binaries and models live in
(`C:\Users\Storm\llm cpp tracefinity\`), its layout, the start script, and the SHA-256 of
every measured artifact (llama.cpp b13547 vulkan, cpu and rocm zips, the GGUF and mmproj).

#### Scenario: Hashes and paths are recorded

- **WHEN** the moved `models\*.gguf` and `downloads\*.zip` are hashed again
- **THEN** they match the table in `docs/usage-llm.md`, and `nix run .#llm-check --
  http://127.0.0.1:8090` answers 200 after the server is started from that folder

# local-llm Specification

## Purpose
The local LLM endpoint for the pipeline (M6): llama.cpp's `llama-server` on the RX 9070 XT
(Windows host, Vulkan), reachable from WSL at loopback, with a client probe in the flake and
Tracefinity tool naming proven through it.

## Requirements

### Requirement: The local endpoint is reachable from the guest and documented

The flake MUST provide `packages.llm-check` / `apps.llm-check` that probe `<url>/v1/models`,
print the model ids and the consumer environment lines, and fail non-zero with a message when
no endpoint answers. The Route B procedure (host llama.cpp Vulkan build, model files,
`llama-server` flags) and the measured GPU/CPU throughput MUST be documented.

#### Scenario: The probe prints the model and the consumer env

- **WHEN** `llm-check http://127.0.0.1:8090` runs while llama-server answers
- **THEN** it prints `GET … -> 200`, the model id `models/Qwen3VL-4B-Instruct-Q4_K_M.gguf`
  and the Tracefinity/SolidCraft lines

#### Scenario: Nothing answers

- **WHEN** no server listens on the URL
- **THEN** the probe prints `GET <url>/v1/models -> 000` and "no endpoint on <url>", and
  exits non-zero

### Requirement: Tracefinity tool naming runs through the local endpoint

One Tracefinity trace with the naming provider set to the local llama-server MUST produce a
model-suggested tool name (not the generic `tool N` label); the configuration is the
`openrouter` provider pointed at `OPENROUTER_URL` because llama-server does not serve
Ollama's `/api/chat`.

#### Scenario: A trace names the tool

- **WHEN** the packaged launcher runs with `TOOL_LABEL_PROVIDER=openrouter`,
  `OPENROUTER_URL=http://127.0.0.1:8090/v1/chat/completions`, `OPENROUTER_API_KEY` non-empty
  and `OPENROUTER_LABEL_MODEL=models/Qwen3VL-4B-Instruct-Q4_K_M.gguf`, and the fixture photo
  is traced with isnet
- **THEN** the polygon label and the saved tool name are `t-shaped tool`

#### Scenario: The endpoint is vision-capable

- **WHEN** a chat completion with an `image_url` data URL is posted to
  `http://127.0.0.1:8090/v1/chat/completions`
- **THEN** the server answers 200 and the response names the object in the image
  (`{"name":"hammer"}` for the fixture photo)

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

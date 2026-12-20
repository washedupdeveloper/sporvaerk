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

### Requirement: The local LLM files live on the host and are documented

`docs/usage-llm.md` MUST name the folder the binaries and models live in
(`C:\Users\Storm\llm cpp tracefinity\`), its layout, the start script, and the SHA-256 of
every measured artifact (llama.cpp b13547 vulkan, cpu and rocm zips, the GGUF and mmproj).

#### Scenario: Hashes and paths are recorded

- **WHEN** the moved `models\*.gguf` and `downloads\*.zip` are hashed again
- **THEN** they match the table in `docs/usage-llm.md`, and `nix run .#llm-check --
  http://127.0.0.1:8090` answers 200 after the server is started from that folder

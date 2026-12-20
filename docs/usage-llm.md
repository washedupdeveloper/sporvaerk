# Local LLM endpoint (RX 9070 XT, Windows host — Route B)

M6 gives the pipeline one local endpoint: **llama.cpp's `llama-server` for Windows with the
Vulkan backend**, running on the host GPU and reached from WSL over loopback (`.wslconfig`
sets `networkingMode=mirrored`, so `127.0.0.1` is shared both ways). The model is
`Qwen3-VL-4B-Instruct` (Q4_K_M + mmproj Q8_0) — the vision model Tracefinity's tool naming
expects (`qwen3-vl:4b`'s family).

## Why the host, not the guest (measured 2026-12-20)

- Guest has `/dev/dxg` (D3D12 paravirt) but **no `/dev/kfd`** and **no Vulkan driver**:
  `vulkaninfo --summary` → `vkCreateInstance: Found no drivers!`. So neither ROCm (needs
  `librocdxg`, not in nixpkgs) nor Vulkan-dzn works in the guest.
- The host's Vulkan driver sees the card directly:
  `ggml_vulkan: 0 = AMD Radeon RX 9070 XT (AMD proprietary driver) | fp16: 1 | bf16: 1 | int dot: 1 | matrix cores: KHR_coopmat_m1`.

## Where it lives (2026-12-20)

`C:\Users\Storm\llm cpp tracefinity\` — the owner's folder name; the path has spaces, quote it:

| path | what |
| --- | --- |
| `llama-b13547-vulkan\` | llama.cpp b13547 Windows Vulkan build (the server) |
| `llama-b13547-cpu\` | the CPU build used for the baseline |
| `llama-b13547-rocm-10.0\` | the ROCm build (falls back to CPU without the ROCm runtime — `docs/research/amd-ai-stack.md`) |
| `models\` | `Qwen3VL-4B-Instruct-Q4_K_M.gguf` (2.5 GB), `mmproj-Qwen3VL-4B-Instruct-Q8_0.gguf` (0.45 GB) |
| `downloads\` | the three zips (hashes below) |
| `start-llama-server.cmd` | starts the server; paths are relative to the script (`%~dp0`) |

On the host (or double-click `start-llama-server.cmd`):

```bat
cd /d "C:\Users\Storm\llm cpp tracefinity"
llama-b13547-vulkan\llama-server.exe -m models\Qwen3VL-4B-Instruct-Q4_K_M.gguf ^
  --mmproj models\mmproj-Qwen3VL-4B-Instruct-Q8_0.gguf ^
  -ngl 99 -c 16384 --host 127.0.0.1 --port 8090 --jinja
```

The files were downloaded from `https://github.com/ggml-org/llama.cpp/releases` (b13547: the
Windows builds are on the moving `bNNNNN` tag, not the `v1.x` release) and
`Qwen/Qwen3-VL-4B-Instruct-GGUF` (the vision model Tracefinity's tool naming expects —
`qwen3-vl:4b`'s family). Recorded SHA-256 of the measured artifacts (2026-12-20):

| file | sha256 |
| --- | --- |
| `llama-b13547-bin-win-vulkan-x64.zip` | `da9f7287425d513bf163f0851edd627f0e7b9b2c0d524a56143236a31a6a47e8` |
| `llama-b13547-bin-win-cpu-x64.zip` | `7329563060509840fcfcb8ff527b4f2e446464c8cdc309c338343000444ec77a` |
| `llama-b13547-bin-win-rocm-10.0-x64.zip` | `e108955e6c8678db03d442a14c60b398535db12f2479ca22ad068ce1f553a600` |
| `Qwen3VL-4B-Instruct-Q4_K_M.gguf` | `66358cb18bb6b3b1b6675aa412c7a88ef01d228f481184d13668e5201c730a0a` |
| `mmproj-Qwen3VL-4B-Instruct-Q8_0.gguf` | `30ba2c7dd3127a4561b6cba9d13d0f711c91bdb38742e2f56d73c8cb596bd06d` |

`nix run .#llm-check -- http://127.0.0.1:8090` probes `/v1/models` and prints the consumer
env lines. From WSL `curl http://127.0.0.1:8090/v1/models` answers 200 with the model id
`models/Qwen3VL-4B-Instruct-Q4_K_M.gguf` and `capabilities: ["completion","multimodal"]`.

## Measured throughput (`llama-bench`, same GGUF, build f8de65784 / b13547)

| backend | threads | pp512 (t/s) | tg128 (t/s) |
| --- | --- | --- | --- |
| Vulkan, RX 9070 XT (`-ngl 999`) | — | **7438.50 ± 146.34** | **194.26 ± 0.29** |
| CPU (win-cpu build) | 12 | 426.69 ± 5.34 | 23.69 ± 0.07 |

GPU vs CPU: 17.4× prompt, 8.2× decode. (Small 4B model: above the 9B/14B community numbers;
a bigger model will be slower per token.)

## Consumers

- **Tracefinity tool naming** — its `ollama` provider posts to Ollama's `/api/chat`, which
  `llama-server` does not implement (404 measured). Use the `openrouter` provider pointed at
  the local endpoint instead; it is any OpenAI-compatible chat-completions URL that accepts
  `image_url` parts, and it requires a non-empty key (any string). The wrapper does all four
  variables (defaults, overridable from the environment) and forwards the launcher's args:

  ```bash
  nix run .#tracefinity-local -- --data-dir DIR --port 3905
  # equal to:
  # TOOL_LABEL_PROVIDER=openrouter OPENROUTER_API_KEY=local-key-not-needed \
  # OPENROUTER_URL=http://127.0.0.1:8090/v1/chat/completions \
  # OPENROUTER_LABEL_MODEL=models/Qwen3VL-4B-Instruct-Q4_K_M.gguf \
  # nix run .#tracefinity -- --data-dir DIR --port 3905
  ```

  `tracefinity-local --print-naming-env` prints the four lines without booting anything
  (`checks.tracefinity-local-surface`). One trace of the fixture photo through it gave the
  saved tool name **`t-shaped tool`** (the model answered `{"name":"t-shaped tool"}` for the
  crop; the direct vision probe on the whole photo said `{"name":"hammer"}`). Without the
  endpoint the provider falls back to the generic `tool N` label.

- **SolidCraft assistant** — add an OpenAI-compatible endpoint in Preferences › Assistant
  with base URL `http://127.0.0.1:8090/v1` and model id
  `models/Qwen3VL-4B-Instruct-Q4_K_M.gguf` (the app keys go to the OS keychain; a loopback
  endpoint needs none). SolidCraft needs native tool calling: the 4B vision model is the
  *naming* choice; the hosted `deepseek-v4.1-flash-1017` stays the assistant model per O8
  until a local model passes `bench-assistant` — the harness is `scripts/auth-proxy.py`-free
  for loopback endpoints (it accepts a keyless local URL directly).

## Not taken

- **Route A (WSL + ROCm)**: requires a `librocdxg` package (the ROCm `libhsa-runtime64` DXG
  provider) that nixpkgs does not carry, with NixOS-WSL #655 still open; the Vulkan-in-WSL
  path is broken on this card (Mesa dzn fails D3D12 device creation, #42301; confirmed by
  `vulkaninfo`). Revisit only if nixpkgs gains `librocdxg`.
- `services.ollama` module for phoenix: not applicable on Route B (server is the Windows
  binary; the flake only carries the client probe `llm-check`).

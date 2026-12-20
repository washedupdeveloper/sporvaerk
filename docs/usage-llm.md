# Local LLM endpoint (RX 9070 XT, Windows host — Route B, optional spare)

**Status: not used by the pipeline (owner decision 2026-12-20).** Tracefinity's bundled
models trace masks but cannot name tools; upstream's optional naming wants an external
vision LLM. Running a 3.4 GB vision-LLM server just to label polygons is not wanted: tool
names are set by hand in Tracefinity's Tool editor (the default `tool N` labels) or by
Hermes looking at the photo. SolidCraft's assistant runs on hosted
`deepseek-v4.1-flash-1017`. This page and `llm-check` stay as the record of a measured
spare — **the files were deleted on 2026-12-20**; recreate the folder from the recipe and
hashes below if a local model is ever wanted.

The spare is **llama.cpp's `llama-server` for Windows with the Vulkan backend**, on the host
GPU, reached from WSL over loopback (`.wslconfig` sets `networkingMode=mirrored`, so
`127.0.0.1` is shared both ways). The model is `Qwen3-VL-4B-Instruct` (Q4_K_M + mmproj Q8_0).

## Why the host, not the guest (measured 2026-12-20)

- Guest has `/dev/dxg` (D3D12 paravirt) but **no `/dev/kfd`** and **no Vulkan driver**:
  `vulkaninfo --summary` → `vkCreateInstance: Found no drivers!`. So neither ROCm (needs
  `librocdxg`, not in nixpkgs) nor Vulkan-dzn works in the guest.
- The host's Vulkan driver sees the card directly:
  `ggml_vulkan: 0 = AMD Radeon RX 9070 XT (AMD proprietary driver) | fp16: 1 | bf16: 1 | int dot: 1 | matrix cores: KHR_coopmat_m1`.

## Where it lived (folder deleted 2026-12-20)

The owner deleted `C:\Users\Storm\llm cpp tracefinity\` on 2026-12-20 (5.5 GB of builds,
models and zips). What was there — recreate it from the download sources and hashes below:

`C:\Users\Storm\llm cpp tracefinity\` — the folder name had spaces, quote it:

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

## If a consumer is wanted later

- Tracefinity's `ollama` provider posts to Ollama's `/api/chat`, which `llama-server` does
  not implement (404 measured); the `openrouter` provider pointed at
  `http://127.0.0.1:8090/v1/chat/completions` does work with it — one measured trace named a
  tool `t-shaped tool` (and the direct vision probe of the photo said `{"name":"hammer"}`).
  That wiring (`tracefinity-local`) was deliberately removed; export the four variables by
  hand only for an experiment:
  `TOOL_LABEL_PROVIDER=openrouter OPENROUTER_API_KEY=local-key-not-needed
  OPENROUTER_URL=http://127.0.0.1:8090/v1/chat/completions
  OPENROUTER_LABEL_MODEL=models/Qwen3VL-4B-Instruct-Q4_K_M.gguf`.
- Tracefinity's default `TOOL_LABEL_PROVIDER=none` keeps the generic `tool N` labels; rename
  in the Tool editor before saving, or ask Hermes to name the traced tools from the photo.
- SolidCraft: an OpenAI-compatible endpoint `http://127.0.0.1:8090/v1` with model id
  `models/Qwen3VL-4B-Instruct-Q4_K_M.gguf` can be added in Preferences › Assistant, but the
  4B vision model is the naming model, not a `bench-assistant` candidate — the hosted
  `deepseek-v4.1-flash-1017` stays the assistant model (O8).
- The files were deleted on 2026-12-20 (`C:\Users\Storm\llm cpp tracefinity\` is gone);
  `llm-check` only needs a URL and `packages.llm-check` stays as the probe.

## Not taken

- **Route A (WSL + ROCm)**: requires a `librocdxg` package (the ROCm `libhsa-runtime64` DXG
  provider) that nixpkgs does not carry, with NixOS-WSL #655 still open; the Vulkan-in-WSL
  path is broken on this card (Mesa dzn fails D3D12 device creation, #42301; confirmed by
  `vulkaninfo`). Revisit only if nixpkgs gains `librocdxg`.
- `services.ollama` module for phoenix: not applicable on Route B (server is the Windows
  binary; the flake only carries the client probe `llm-check`).

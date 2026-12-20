# AMD AI stack on the RX 9070 XT (Dec 2026): is it worth opting in?

Assessment for this pipeline (Tracefinity, SolidCraft, local LLM endpoint, RealityScan),
measured where possible on the machine itself. The link the owner meant to attach did not
arrive; this covers the AMD AI stack as offered in late 2026: **Adrenalin AI Bundle**, ROCm
10.2 Windows/PyTorch wheels (TheRock), Lemonade, Amuse, Ollama/LM Studio, and the
llama.cpp Windows backends.

## What is on offer (late 2026)

| Thing | What it is | RX 9070 XT (gfx1201) status |
| --- | --- | --- |
| Adrenalin **AI Bundle** (since 26.1.1) | Optional checkbox in the Adrenalin installer: PyTorch (Windows ROCm), ComfyUI, Ollama, LM Studio, Amuse; ~35 GB | Supported (RX 9000 / RX 7700+). Rough edges: component selection inconsistent, uninstall awkward, install fails where GitHub/HuggingFace are blocked (AMD 26.11.1 known issue); TechPowerUp: "first version", should be its own installer |
| **ROCm 10.2** (2026-11-18) | ROCm SDK, pip wheels / tarball on Windows + Linux; `rocm[libraries,device-gfx1201]`; PyTorch `torch[device-gfx1201]==2.15.0+rocm10.2.0` from `stable.repo.amd.com/rocm/whl-next/` (Python 3.11–3.14); needs Adrenalin 26.11.2 in the matrix | First-class in the ROCm 10.2 matrix; full ROCm is still Linux-first, Windows is the PyTorch subset |
| **Lemonade** (AMD, open source) | Local AI server orchestrating llama.cpp (ROCm/Vulkan), whisper.cpp, stable-diffusion.cpp, Kokoro TTS; OpenAI/Anthropic/Ollama APIs; Windows service | gfx120X Windows/Ubuntu listed; no NPU on a desktop Radeon (9900X3D has no NPU anyway) |
| **Amuse** | Local image/video app; now community-maintained (3.8.x), StableDiffusion.cpp backend with Vulkan/CUDA/ROCm | Works on Radeon; RDNA4 regressions reported around 3.7.3 |
| **Ollama** Windows | Official ROCm list stops at RDNA3; RDNA4 runs **Vulkan** (v0.40.21 Windows ROCm build ships gfx1201 kernels; ROCm only when a ROCm v7/HIP7 driver stack is present) | Vulkan by default; nothing over llama.cpp Vulkan |
| **llama.cpp** Windows backends | `bin-win-vulkan-x64` (31 MB), `bin-win-rocm-10.0-x64` (460 MB), cpu, cuda, sycl, openvino, opencl-adreno | Vulkan measured here (below); ROCm build needs the ROCm/HIP runtime installed |
| Ryzen AI / NPU software | XDNA NPU tooling | Not applicable: Ryzen 9 9900X3D has no NPU |
| DirectML, ZLUDA | torch-directml (legacy), CUDA translator | Older/less maintained; not a reason to opt in |

## Measured on this machine (2026-12-20)

Same GGUF (`Qwen3VL-4B-Instruct-Q4_K_M.gguf`, 2.32 GiB), `llama-bench -p 512 -n 128 -r 2`
(build f8de65784 / b13547), Adrenalin driver 32.0.32031.5009 (2026-12-13):

| backend | pp512 (t/s) | tg128 (t/s) |
| --- | --- | --- |
| Vulkan (`bin-win-vulkan-x64`, `-ngl 999`) | 7438.50 ± 146.34 | **194.26 ± 0.29** |
| CPU (12 threads) | 426.69 ± 5.34 | 23.69 ± 0.07 |
| ROCm build (`bin-win-rocm-10.0-x64`, no ROCm runtime installed) | 420.71–436.31 | 23.26–23.60 |

The ROCm build loaded only `ggml-rpc` and `ggml-cpu`: `ggml-hip.dll` did not load without the
ROCm/HIP runtime present (the zip ships just `amdhip64_7.dll`, `amd_comgr.dll`,
`rocm_kpack.dll`), so llama-bench fell back to CPU speed. Making it run means installing the
ROCm runtime (the AI Bundle or a pip `rocm[libraries,device-gfx1201]` venv).

## What the community scoreboards say for LLM decode

- llama.cpp scoreboards (Llama 2 7B Q4_0) on RX 9070 XT: **Vulkan tg128 ~137 t/s vs ROCm
  ~101 t/s**; pp512 is a wash (~5,000 vs ~5,050). Same direction in same-day comparisons:
  Vulkan ~23–35 % faster at token generation; ROCm steadier/possibly faster at prefill and
  long context (one report: ROCm held 287 t/s prompt at 32k where Vulkan fell to ~100).
- For **diffusion** (PyTorch/ComfyUI) ROCm is the usable path: ComfyUI on ROCm 10.1 PyTorch
  reports ~0.9–1.3 s/it at 2 MP for Qwen-Image Turbo on a 9070 XT; one same-model diffusion
  comparison put ROCm ~6 % ahead of Vulkan on Q4_K GGUF.

## Verdict for this pipeline

**Not worth opting in now** — nothing in the pipeline gains:

| Workload | Today | Would AMD AI stack help? |
| --- | --- | --- |
| Local LLM endpoint (llama.cpp Vulkan on Windows) | 194 t/s decode (4B Q4), vision naming works, SolidCraft candidate | No: ROCm is slower than Vulkan for decode on this card, and slower still until the ROCm runtime is installed (measured CPU fallback) |
| Tracefinity tracing (ONNX isnet/birefnet) | CPU 0.8–3.6 s per trace | No: Tracefinity supports CPU/CUDA only; MIGraphX EP would need a Tracefinity patch plus the nixpkgs ROCm 7.2.4 vs MIGraphX-10.2 wheel skew; and IS-Net/BiRefNet under MIGraphX is unverified |
| Tracefinity naming | llama-server via `OPENROUTER_URL` | Already works (t-shaped tool) |
| RealityScan | Windows app, its own GPU path | No ROCm needed |
| WSL guest | Vulkan: no drivers; ROCm: no `/dev/kfd`, `librocdxg` not in nixpkgs | Cannot use it from WSL without packaging `librocdxg` |
| SolidCraft assistant | hosted deepseek-v4.1-flash-1017 (11/11) | Local candidate needs a model that passes bench-assistant, not a backend swap |

**When it does become worth it**: if a PyTorch workload enters the pipeline — local image
generation (ComfyUI/Amuse), Whisper/audio, embeddings, or LoRA fine-tuning — then install the
narrow route, not the bundle:

1. Create a throwaway venv (Python 3.11–3.14) and install AMD's wheels:
   `python -m pip install --index-url https://stable.repo.amd.com/rocm/whl-next/ "torch[device-gfx1201]==2.15.0+rocm10.2.0" "torchvision[device-gfx1201]==0.29.2+rocm10.2.0" "torchaudio==2.11.1+rocm10.2.0"`,
   then confirm `torch.cuda.is_available()` is True. Needs Adrenalin 26.11.2 or newer.
2. Expect the known rough edges on gfx1201 Windows: TheRock #7992 (SDPA kernels broke in
   torch 2.12+rocm7.14.1/10.0, fixed in nightlies), #9827 (out-of-bounds index hangs → TDR),
   ROCm #6458 (HIP crash when the monitor is on the iGPU instead of the 9070 XT); AMD's own
   docs warn that Llama-Factory/Unsloth training "might experience GPU resets or crashes" on
   RX 9070 series; no xformers/flash-attn/bitsandbytes on Windows ROCm.
3. Skip: the full AI Bundle (35 GB, awkward uninstall, installer failures on blocked
   networks) unless a turnkey ComfyUI/Ollama/LM-Studio/Amuse set is wanted; Ryzen AI NPU
   software (no NPU); DirectML; ZLUDA; `HSA_OVERRIDE_GFX_VERSION` (not for gfx1201).

# Tasks — assess-amd-ai-stack

- [x] 1.1 Measure the llama.cpp ROCm build against Vulkan on the same GGUF on this host.
  prove: `bin-rocm/llama-bench.exe -m Qwen3VL-4B-Instruct-Q4_K_M.gguf -p 512 -n 128 -ngl 999`:
  only `ggml-rpc` and `ggml-cpu` backends load (no `ggml-hip`), result CPU-speed
  420.71–436.31 pp512 / 23.26–23.60 tg128 vs Vulkan 7438.50 / 194.26.
- [x] 1.2 Survey the stack and its gfx1201 Windows status with sources.
  prove: `docs/research/amd-ai-stack.md` table (AI Bundle ~35 GB 26.1.1+; ROCm 10.2 matrix
  Adrenalin 26.11.2; PyTorch `torch[device-gfx1201]==2.15.0+rocm10.2.0`; Lemonade backends;
  Amuse community-maintained; Ollama Windows ROCm stops at RDNA3; TheRock issues #7992/#9827;
  ROCm #6458).
- [x] 1.3 Record the verdict and its trigger condition in the docs and DECISIONS.
  prove: `DECISIONS.md` "Is the AMD AI stack … worth opting into?" row; change archived.

docs-only change (`skip_specs: true`).

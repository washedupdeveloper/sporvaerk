# Assess the AMD AI stack for this pipeline

## Why

The owner asked whether opting into AMD's AI stack (Adrenalin AI Bundle, ROCm 10.2 Windows,
Lemonade, Amuse, Ollama/LM Studio, llama.cpp ROCm builds) is worth it on the RX 9070 XT.
The link meant to illustrate "things like this" did not arrive, so the assessment covers the
whole stack as offered in late 2026 and is anchored on a direct measurement on this machine.

## What Changes

- `docs/research/amd-ai-stack.md`: what each option is and its gfx1201 status; the measured
  llama-bench comparison (Vulkan 7438.50/194.26 t/s vs CPU 426.69/23.69 vs the llama.cpp
  ROCm zip falling back to CPU 436/23.6 without the ROCm runtime); community scoreboard
  evidence (Vulkan ahead at decode on this card, ROCm for PyTorch diffusion); known gfx1201
  Windows ROCm issues; and the verdict: not worth opting in now, with the narrow pip-venv
  route if a PyTorch workload appears.
- `DECISIONS.md`: one row in "Resolved by research".

Docs-only change (`skip_specs: true`): no code, no spec delta.

## Out of scope

- Actually installing the ROCm runtime / AI Bundle (decision is "not now"; the install path
  is documented so it can be done deliberately later).
- PyTorch workloads themselves (none in the pipeline today).

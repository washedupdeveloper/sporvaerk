# Retire local-LLM tool naming: names are manual or by Hermes

## Why

The owner rejected running a local LLM endpoint just to label traced tools: Tracefinity's
bundled ONNX models already do the tracing (masks), and automatic naming is optional upstream
(it needs an external vision LLM). Tool names will be set manually in Tracefinity's Tool
editor or by Hermes from the photo.

## What Changes

- `nix/tracefinity.nix`: `tracefinity-local` (package, app) and `checks.tracefinity-local-surface`
  removed — the launcher is the only entry point again.
- `docs/usage-llm.md`: marked an **optional spare**, not used by the pipeline; the wrapper
  recipe is gone, the naming env is a footnote for experiments only.
- `docs/usage-tracefinity.md`: notes say `TOOL_LABEL_PROVIDER` stays `none` and names are
  manual; the bundled ONNX models cannot name anything.
- `DECISIONS.md`: row "How are traced tools named?"; `MILESTONES.md` M6 status updated.
- Spec `local-llm`: the two naming requirements removed; the endpoint probe
  (`packages.llm-check`) and the file-location requirement stay.
- `llama-server.exe` stopped (the spare files remain at `C:\Users\Storm\llm cpp tracefinity\`).

## Out of scope

- Deleting the model files (owner's call; offered).
- Tracefinity's bundled ONNX tracing models (unchanged, still the default tracer).

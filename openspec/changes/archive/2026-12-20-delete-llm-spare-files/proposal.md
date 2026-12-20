# Delete the retired LLM spare files

## Why

The local LLM endpoint was retired from the pipeline (naming is manual / by Hermes). The
owner asked to delete `C:\Users\Storm\llm cpp tracefinity\` (5.5 GB of llama.cpp builds,
the GGUF + mmproj and the zips).

## What Changes

- Folder deleted on the host (was empty of running processes: `llama-server` stopped and
  `C:\Users\Storm\llm` already removed in `m6-tracefinity-local-wiring`).
- `docs/usage-llm.md`, `DECISIONS.md` (naming row) and `MILESTONES.md` (M6 status) updated:
  the files were deleted 2026-12-20; the docs keep the download sources, recipe and hashes to
  recreate them; `packages.llm-check` stays as the probe.

Docs-only change (`skip_specs: true`); no code or spec change.

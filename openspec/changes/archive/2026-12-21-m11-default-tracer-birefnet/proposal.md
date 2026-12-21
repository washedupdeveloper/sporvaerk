# BiRefNet Lite as the default tracer

## Why

Tracefinity's default tracer is the first id in `TRACERS` (`available_tracers[0]`) and the UI
preselects that first entry. The launcher lists `isnet` first, so the default tracing used
IS-Net, the weaker of the two local models; BiRefNet Lite is the best packaged model that
runs on this CPU-only host.

## What Changes

- `nix/tracefinity-launcher.sh`: `TRACERS="birefnet-lite,isnet"` (order is the default).
- `nix/tracefinity.nix` (`tracefinity-surface`): asserts the launcher's `TRACERS` order.
- `tests/e2e-tracefinity.py`: asserts `GET /api/api-keys` reports `provider_label`
  `BiRefNet Lite` and `tracers[0].id == "birefnet-lite"`.
- Spec delta (MODIFIED requirement "Only packaged tracers are offered"), docs
  `docs/usage-tracefinity.md`, `openspec/project.md`, DECISIONS D21, MILESTONES M11.

## Out of scope

- `birefnet-general` (upstream marks it GPU-required) and `inspyrenet` (needs torch).
- A module option for the tracer order: the packaged list is a property of the package.

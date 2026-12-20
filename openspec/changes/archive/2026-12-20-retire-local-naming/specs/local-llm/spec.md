## REMOVED Requirements

### Requirement: Tracefinity tool naming runs through the local endpoint

**Reason**: Owner decision 2026-12-20 — tool naming is manual (Tracefinity's Tool editor) or
done by Hermes from the photo; running a vision-LLM endpoint just to label polygons is not
wanted. Tracefinity's bundled ONNX models only trace masks.

**Migration**: leave `TOOL_LABEL_PROVIDER` unset (`none`): traced polygons keep the generic
`tool N` labels and are renamed in the Tool editor, or Hermes names them from the photo.
`docs/usage-llm.md` keeps the endpoint as an optional, measured spare.

### Requirement: Tracefinity runs with local naming through the `tracefinity-local` wrapper

**Reason**: Same owner decision — the wrapper, its app entry and
`checks.tracefinity-local-surface` are removed.

**Migration**: `nix run .#tracefinity` is the only Tracefinity entry point again.

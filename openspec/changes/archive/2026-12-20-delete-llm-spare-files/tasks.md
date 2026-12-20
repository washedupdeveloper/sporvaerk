# Tasks — delete-llm-spare-files

- [x] 1.1 Delete `C:\Users\Storm\llm cpp tracefinity\`.
  prove: `powershell Test-Path 'C:\Users\Storm\llm cpp tracefinity'` → `False`.
- [x] 1.2 Update `docs/usage-llm.md`, `DECISIONS.md`, `MILESTONES.md` to record the deletion.
  prove: `nix flake check --keep-going` (openspec validate --all --strict included).

docs-only change (`skip_specs: true`).

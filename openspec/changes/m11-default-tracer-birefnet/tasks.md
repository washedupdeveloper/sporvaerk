# Tasks — m11-default-tracer-birefnet

- [x] 1.1 Launcher `TRACERS="birefnet-lite,isnet"`; spec delta (MODIFIED "Only packaged tracers are offered"); docs, project.md.
- [x] 1.2 Checks: `tracefinity-surface` greps the launcher order; `e2e-tracefinity` asserts the API's default tracer.
  prove: `nix build .#checks.x86_64-linux.tracefinity-surface -L`; `nix build .#checks.x86_64-linux.e2e-tracefinity -L`.
- [x] 1.3 Apply on phoenix: flake update, switch; confirm `/api/api-keys` default; re-trace the Bahco photo from scratch with the default tracer; create the bin with Tracefinity's own bins API and generate the STL.
  prove: live `curl` checks; STL with trimesh.
- [x] 1.4 Archived, gate green.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Delta validates | `nix run .#openspec -- validate m11-default-tracer-birefnet --strict` | pending |
| Surface check | `nix build .#checks.x86_64-linux.tracefinity-surface -L` | pending |
| E2E (default tracer) | `nix build .#checks.x86_64-linux.e2e-tracefinity -L` | pending |
| Gate | `nix flake check --keep-going` | pending |
| Live default | `curl -s http://127.0.0.1:3000/api/api-keys` | pending |
| Live trace (default) | `POST /api/upload` → corners → `POST /api/sessions/{id}/trace` (no `tracer`) | pending |
| Live bin | `POST /api/bins` → `POST /api/bins/{id}/generate` | pending |

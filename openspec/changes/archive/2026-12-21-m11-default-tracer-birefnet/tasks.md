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
| Delta validates | `nix run .#openspec -- validate m11-default-tracer-birefnet --strict` | `Change 'm11-default-tracer-birefnet' is valid`; `validate --all --strict` 10 passed, 0 failed |
| Surface check | `nix build .#checks.x86_64-linux.tracefinity-surface -L` | `PASS help is side-effect free, version names 0.12.0, unknown arguments refused, stadium slot shipped, birefnet-lite default tracer` |
| E2E (default tracer) | `nix build .#checks.x86_64-linux.e2e-tracefinity -L` | `all scenarios passed` incl. `the default tracer is BiRefNet Lite`; `PASS no children survive the launcher` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Live default | `curl -s http://127.0.0.1:3000/api/api-keys` | `{\"provider_label\":\"BiRefNet Lite\",\"tracers\":[{\"id\":\"birefnet-lite\"},{\"id\":\"isnet\"}]}` after phoenix switch to sporvaerk `a2c07b5` |
| Live trace (default) | upload `16a1002010057c3f.png` → corners (A4 quad) → `POST /api/sessions/{id}/trace` with no `tracer` | 200, 8.5 s, 1 polygon, 241 pts; saved as `bahco-4130` scaled to 120.00 × 80.84 mm (factor 0.06276 against the synthetic A4 quad) |
| Live bin | `POST /api/bins {name: bahco-4130, tool_ids: [tid]}` → `POST /api/bins/{id}/generate` | bin id `addf3dd2-7595-4cd6-a902-6fcf8fc7d179`, grid 4 × 3, 4 height units, cutout depth 20 mm, clearance 1.0, magnets true; STL 1 640 084 B, 32 800 faces, watertight, extents 167.5 × 125.5 × 32.4 mm, volume 513 728.4 mm³ |

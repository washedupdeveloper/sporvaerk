# Tasks — retire-local-naming

- [x] 1.1 Spec delta: remove the two naming requirements from `local-llm`; keep the endpoint probe and file-location ones.
  prove: `nix run .#openspec -- validate retire-local-naming --strict`.
- [x] 1.2 Remove `tracefinity-local` (package, app, check) from `nix/tracefinity.nix`.
  prove: `git diff 6d88d6b^ -- nix/tracefinity.nix` is empty (restored to the pre-wrapper file).
- [x] 1.3 Stop `llama-server.exe`; docs (`usage-llm.md`, `usage-tracefinity.md`), `DECISIONS.md`, `MILESTONES.md` updated.
  prove: `Get-Process llama-server` → none; `curl http://127.0.0.1:8090/v1/models` → connection refused.
- [x] 1.4 Change archived and gate green.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Wrapper removed | `git diff 6d88d6b^ -- nix/tracefinity.nix` | empty output (file identical to pre-wrapper commit) |
| Server stopped | `Get-Process llama-server` / `curl` | count 0 / no answer on 8090 |
| Gate | `nix flake check --keep-going` | 10 flake checks passed (`tracefinity-local-surface` gone) |

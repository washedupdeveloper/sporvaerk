# Tasks — m10-tracefinity-open-auth

- [x] 1.1 Launcher honours `AUTH_MODE` from the environment (default `native`); module option `authMode` (`open` default) sets it.
  prove: `nix build .#checks.x86_64-linux.unit-nixos-module -L`.
- [x] 1.2 Spec: module requirement gains `authMode`, new requirement "The local service runs without a login by default" with three scenarios.
  prove: `nix run .#openspec -- validate --all --strict`.
- [x] 1.3 Phoenix: flake input update, placeholder account removed from `/var/lib/private/tracefinity/storage`, switch, `/api/auth/status` = open and `GET /api/tools` 200 without a cookie.
- [x] 1.4 Docs (`docs/usage-tracefinity.md`), DECISIONS D20, MILESTONES M10; archived, gate green.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Unit: module renders AUTH_MODE | `nix build .#checks.x86_64-linux.unit-nixos-module -L` | PASS StateDirectory, After, ExecStart, ExecStartPost /health, DynamicUser, WantedBy; authMode open default and native override; port option; disabled by default |
| Gate | `nix flake check --keep-going` | all checks passed! |
| OpenSpec | `nix run .#openspec -- validate --all --strict` | 10 passed, 0 failed |
| Live: open mode | `curl -s http://127.0.0.1:3000/api/auth/status` | `{"mode":"open","setup_required":false,"authenticated":false}` after removing users.json + auth_tokens.json and switching phoenix (unit `Environment=AUTH_MODE=open`) |
| Live: library without login | `curl -s http://127.0.0.1:3000/api/tools` | 200 without a cookie; the two Bahco tools still listed (`bahco-4130 (birefnet-lite)` 241 pts, `bahco-4130` 256 pts) |

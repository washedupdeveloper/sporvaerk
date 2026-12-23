# Tasks — m60-serve-on-the-lan

- [x] 1.1 Spec delta: `--host` on the launcher; module `host` + `authSetupEnabled` with the two
  assertions.
- [x] 1.2 Launcher `--host` (IPv4 literal, default 127.0.0.1), nginx `listen ${HOST}:${PORT}`,
  serving line, usage.
- [x] 1.3 Module: `host`, `authSetupEnabled`, `ExecStart --host`, `AUTH_SETUP_ENABLED`, the two
  assertions.
- [x] 1.4 Tests: `unit-nixos-module` (default `--host 127.0.0.1`, LAN unit, both refusals, loopback
  open not refused), `tracefinity-surface` (`--host` help + bad values refused), `e2e.sh`
  (default conf loopback-only; `--host 0.0.0.0` binds all interfaces, `/health` answers, no
  survivors).
- [x] 1.5 docs `usage-tracefinity.md` section, `MILESTONES.md` M60, `DECISIONS.md` row.
- [x] 1.6 Gate green, archived, committed, pushed, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Launcher accepts `--host`, validates IPv4 | `nix build .#checks.x86_64-linux.tracefinity-surface` | PASS |
| Module unit: default, 0.0.0.0 allowed shape, refusals | `nix build .#checks.x86_64-linux.unit-nixos-module` | PASS |
| e2e: default loopback, `--host 0.0.0.0` binds, /health, no survivors | `nix flake check --keep-going -L` | PASS default nginx listens on 127.0.0.1 only; PASS --host 0.0.0.0 binds nginx on every interface, /health answers on loopback, nothing survives it |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; openspec 10 passed 0 failed; unit-nixos-module PASS; tracefinity-surface PASS; e2e all scenarios passed |
| Module assertions evaluated | `nix eval` on the module with `host = "0.0.0.0"` | 2 assertion messages: AUTH_MODE open, authSetupEnabled true |
| Live | phoenix `flake.lock` updated to the M60 commit; rebuild | default unit unchanged in effect: `--host 127.0.0.1`, loopback only |

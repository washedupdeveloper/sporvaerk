# Tasks — m7b-tracefinity-module

- [x] 1.1 Spec delta: `tracefinity` gains the NixOS module requirement (unit contract, default off, port option).
  prove: `nix run .#openspec -- validate m7b-tracefinity-module --strict`.
- [x] 1.2 `nix/tracefinity-module.nix` + `flake.nixosModules.tracefinity`; `checks.unit-nixos-module` asserts the rendered unit, the default-off and the port override.
  prove: `nix build .#checks.x86_64-linux.unit-nixos-module -L`.
- [x] 1.3 `docs/usage-tracefinity.md`, `DECISIONS.md` (D14, O2) and `MILESTONES.md` (M7b status) updated.
  prove: grep of the section and rows.
- [x] 1.4 Change archived, gate green.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Delta validates | `nix run .#openspec -- validate m7b-tracefinity-module --strict` | `Change 'm7b-tracefinity-module' is valid`; after archive `validate --all --strict` 6 passed, 0 failed |
| Unit check | `nix build .#checks.x86_64-linux.unit-nixos-module -L` | `PASS StateDirectory, After, ExecStart, ExecStartPost /health, DynamicUser, WantedBy; port option; disabled by default` |
| Module exported | `nix eval .#nixosModules --apply builtins.attrNames` | `[ "tracefinity" ]` |
| Gate | `nix flake check --keep-going` | `all checks passed!`; `checks.x86_64-linux` holds 16 checks, `unit-nixos-module` among them |

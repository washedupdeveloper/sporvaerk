# Expose a NixOS module that runs Tracefinity as a service

## Why

M7b: phoenix runs Tracefinity on `workstation` as a systemd unit. phoenix consumes this
repository as a pinned flake input, so the module that defines the unit belongs here, beside
the launcher it starts, not in phoenix.

## What Changes

- `nixosModules.tracefinity` (from `nix/tracefinity-module.nix`) is exported by `flake.nix`:
  options `services.sporvaerk.tracefinity.{enable,port}`, systemd unit
  `sporvaerk-tracefinity` running `${package}/bin/tracefinity --data-dir
  /var/lib/tracefinity --port <port>`, `StateDirectory=tracefinity` (the launcher seeds the
  pinned models there on start), `After=network.target`, `DynamicUser=yes`, and an
  `ExecStartPost` script that polls `GET http://127.0.0.1:<port>/health` until it answers 200.
- `checks.unit-nixos-module` evaluates the module against the pinned nixpkgs and asserts the
  rendered unit (StateDirectory, After, ExecStart, health probe, DynamicUser, WantedBy), the
  default-off option, and the port override.
- `docs/usage-tracefinity.md` documents the service; `DECISIONS.md` (D14, O2) and
  `MILESTONES.md` (M7b status) record it.

## Out of scope

- phoenix's own wiring (the input, `clan.specialArgs`, enabling on `workstation`) lives in the
  phoenix repository.
- M7a (RealityScan handoff) is a separate change.

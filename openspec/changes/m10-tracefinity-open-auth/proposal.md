# Open auth for the local Tracefinity service

## Why

The workstation service (`sporvaerk-tracefinity`, loopback only, one user) asks for an email
and password that nothing uses: Tracefinity 0.12.0 has no mailer, the email is only a
normalised login key, and the first-run setup is a wall before the tool library. Its `open`
auth mode (`AUTH_MODE=open`) serves the `default` storage namespace with no login, which is
what a local tool wants.

## What Changes

- `services.sporvaerk.tracefinity.authMode` option (`open` default, `native` to restore the
  login); the module sets `AUTH_MODE` on the unit.
- `nix/tracefinity-launcher.sh` no longer hard-pins `AUTH_MODE=native`: it defaults to
  `native` and honours the environment (`export AUTH_MODE="${AUTH_MODE:-native}"`).
- `checks.unit-nixos-module` asserts `AUTH_MODE=open` by default and `AUTH_MODE=native` with
  the option; the e2e check (launcher standalone) is unchanged (still native, exercises the
  first-run setup).
- `docs/usage-tracefinity.md`, `DECISIONS.md` D20, `MILESTONES.md` M10.

## Out of scope

- Multi-user accounts, TOTP, the admin API (still available behind `authMode = "native"`).
- Deleting the account files from an existing state dir automatically; it is a documented
  one-time step (Tracefinity refuses to start in open mode while `users.json` holds accounts).

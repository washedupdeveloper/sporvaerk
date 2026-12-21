# Tasks — m16-brand-sporvaerk

- [x] 1.1 Frontend strings: `app/layout.tsx` title + header, `components/AuthGate.tsx` notice (+ its test), `app/login/login-form.tsx`, `app/setup/page.tsx`.
- [x] 1.2 New patch `patches/tracefinity-brand-sporvaerk.patch`, added to `nix/tracefinity.nix` after the bin-layout patch; surface check greps `Welcome to sporvaerk` and refuses a `Tracefinity` left in the built frontend.
- [x] 1.3 `AuthGate.test.tsx` added to the vitest list of `unit-tracefinity-frontend`; e2e checks the served `/setup` and `/login` HTML.
- [x] 1.4 Docs, DECISIONS, MILESTONES M16, spec delta; gate green; archived.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Patches apply in order | `patch -p1 --dry-run` on the upstream source | bin-layout rc=0, brand rc=0 (5 files) |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 14 files / 103 tests passed (AuthGate.test.tsx 20 tests) |
| Surface proof | `nix build .#checks.x86_64-linux.tracefinity-surface -L` | PASS — frontend says `Welcome to sporvaerk`, no `Tracefinity` in the bundle |
| e2e proof | `nix build .#checks.x86_64-linux.e2e-tracefinity -L` | all scenarios passed incl. `the served HTML is branded sporvaerk` and `the login copy is branded sporvaerk` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Live (phoenix) | `nix flake update sporvaerk` -> eae2277, `sudo nixos-rebuild switch --flake .#workstation` (commit 9ad3262) | service active, `/health` 200, UI 200 |
| Live HTML | `GET /setup` and `GET /login` on 127.0.0.1:3000 | `<title>sporvaerk</title>`, `Welcome to sporvaerk`, `Sign in to your sporvaerk account.`, 0 occurrences of `Tracefinity` in either page |
| Live home | `GET /` | header brand `sporvaerk` rendered, 2 occurrences of `sporvaerk` |

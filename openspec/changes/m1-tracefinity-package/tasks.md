# Tasks — m1-tracefinity-package

## 1. Flake skeleton and governance

- [x] 1.1 Flake-parts skeleton: one system, pinned nixpkgs, `apps.openspec`, git-hooks, treefmt, devshell, and the `openspec` / `pre-commit` / `treefmt` checks.
  prove: `nix eval --json .#checks.x86_64-linux --apply 'cs: builtins.attrNames cs'` lists `openspec`, `pre-commit`, `treefmt`; `nix eval --raw .#apps.x86_64-linux.openspec.program` resolves.
- [x] 1.2 OpenSpec bootstrapped; `openspec/project.md` carries the standing rules; this change created with proposal, design, spec delta and tasks.
  prove: `nix run .#openspec -- validate m1-tracefinity-package --strict` exits 0.

## 2. Tracefinity package

- [ ] 2.1 Source pinned: Tracefinity `0.12.0` (`fetchFromGitHub`), frontend standalone built from `pnpm-lock.yaml` with pnpm 10 and Node 24 (`NEXT_PUBLIC_API_URL=""`, `NEXT_TELEMETRY_DISABLED=1`).
  prove: `nix build --no-link --print-out-paths .#tracefinity-frontend` succeeds and the output has `server.js`, `.next/static/` and `public/`.
- [ ] 2.2 Backend Python 3.12 environment from nixpkgs packages, with `manifold3d < 4`; a check imports the modules the app imports.
  prove: `nix build --no-link .#checks.x86_64-linux.unit-backend-imports` succeeds and its log names the imported modules.
- [ ] 2.3 Model weights as fixed-output derivations (`u2netp`, `isnet-general-use`, `birefnet-general-lite`), sha256 pinned and cross-checked against the upstream md5s.
  prove: `nix build --no-link .#tracefinity-models` and `nix path-info` on the three files.
- [ ] 2.4 `apps.tracefinity`: launcher with `--help`, `--data-dir`, `--port`; seeds weights; starts uvicorn (127.0.0.1:8000), Next (127.0.0.1:3001) and nginx (chosen port); traps exit and kills children; `--help` starts nothing.
  prove: `nix run .#tracefinity -- --help` exits 0; `nix build .#checks.x86_64-linux.tracefinity-surface` passes.

## 3. Proof

- [ ] 3.1 Fixture: an A4 calibration photo with one tool outline of known size, committed under `tests/fixtures/`.
  prove: `nix build --no-link .#checks.x86_64-linux.e2e-tracefinity` reads it.
- [ ] 3.2 `checks.e2e-tracefinity` (network off): boots the launcher on a fresh state dir, creates an admin through the CLI, uploads the fixture, sets corners, traces with `isnet`, saves the tool, creates and generates a bin; asserts every scenario of the spec delta, including the refused `inspyrenet` tracer and no leftover process after exit.
  prove: `nix build --no-link .#checks.x86_64-linux.e2e-tracefinity` prints `PASS` for each scenario.
- [ ] 3.3 All checks together, count asserted; docs page `docs/usage-tracefinity.md`; change archived.
  prove: `nix flake check --keep-going` exits 0 and prints a count matching `nix eval --json .#checks.x86_64-linux --apply 'cs: builtins.length (builtins.attrNames cs)'`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Flake skeleton evaluates with the openspec app and three checks | `nix eval --json .#checks.x86_64-linux --apply 'cs: builtins.attrNames cs'` | `["openspec","pre-commit","treefmt"]` |
| OpenSpec CLI resolves from the lock | `nix eval --raw .#apps.x86_64-linux.openspec.program` | `/nix/store/…-openspec-1.14.1/bin/openspec` |

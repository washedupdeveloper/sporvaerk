# Tasks — fixes-port

- [x] 1.1 One commit per fix, each with its test where `fixes` had one.
- [ ] 1.2 Gate: `cargo test --locked`, `pnpm test`, `pnpm check`, `nix flake check`, then archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| backend tests | `cargo test --locked --workspace` | 269 passed |
| lints, format | `cargo clippy --locked --all-targets`, `cargo fmt --check` | one warning already on the base (unused `thiserror` in core) |
| ui | `pnpm test`, `pnpm check`, `pnpm build` | 312 passed, 0 errors, built |
| specs | `nix run .#openspec -- validate fixes-port --strict` | valid |
| gate | `nix flake check --keep-going` | not finished: model downloads blocked in the sandbox |

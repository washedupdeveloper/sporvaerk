# Tasks — r107-label-tool-margin

- [x] 1.1 label_shifts in margin.rs + tests; layout route wiring + 409; UI drag guard.
- [x] 1.2 Spec; gate; commit; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| geom margin | `cargo test -p sporvaerk-geom margin` | 12 passed |
| api label | `cargo test -p sporvaerk-api a_label_` | 3 passed |
| ui | `pnpm check`; `pnpm test`; `pnpm build` | 0/0; 334 passed; built |
| Gate | `nix flake check --keep-going` | all checks passed! |

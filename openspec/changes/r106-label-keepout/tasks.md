# Tasks — r106-label-keepout

- [x] 1.1 label_extents; clamp in layout route; rings answer; UI adoption.
- [x] 1.2 Spec; gate; commit; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| geom | `cargo test -p sporvaerk-geom text` | 4 passed |
| api | `cargo test -p sporvaerk-api a_label_` | 2 passed |
| ui | `pnpm test`; `pnpm check` | 334 passed; 0/0 |
| Gate | `nix flake check --keep-going` | all checks passed! |

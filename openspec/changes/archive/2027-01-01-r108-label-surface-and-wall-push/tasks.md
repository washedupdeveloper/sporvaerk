# Tasks — r108-label-surface-and-wall-push

- [x] 1.1 Surface rule (wall top inside the interior, lip top on the rim); `nudge` fallback.
- [x] 1.2 Tests, spec, gate, commit, archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| surface, lipped interior | probe | raised +1.2128 mm3 = area (1.2128) x depth (1) |
| surface, lipped rim | probe | raised +1.2680 mm3 on the lip top |
| geom suite | `cargo test -p sporvaerk-geom` | 70 passed |
| Gate | `nix flake check --keep-going` | all checks passed! |

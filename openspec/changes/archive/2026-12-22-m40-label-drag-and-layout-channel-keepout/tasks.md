# Tasks — m40-label-drag-and-layout-channel-keepout

- [x] 1.1 `BinEditor.tsx`: drop the label drag's zone lock, the `isInsideCutout`/`pointInRing` helpers and the stale dep.
- [x] 1.2 `components/BinEditor.labels.test.tsx`: label inside an outline drags out; label outside drags in.
- [x] 2.1 backend `services/nesting.py` `channel_half_extents` + `clamp_channels_to_wall`; `api/routes.py` `_layout_bin` clamps after `_apply_layout`.
- [x] 2.2 `tests/test_tracefinity_nesting.py` (+5); `tests/e2e-tracefinity.py` nest/optimise channel keep-out checks.
- [x] 2.3 patch file, `nix/tracefinity.nix` registration, docs.
- [x] 2.4 Gate green, archived.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 33 files / 247 passed (+1 file, +2 `BinEditor.labels.test.tsx`: a label anchored inside a tool outline drags out of it; a label on the bin surface drags into an outline) |
| Backend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-nesting -L --no-link` | 26 passed (+5: channel pulled inside the shrunken grid to 166.4; inside keep-out untouched; wider than keep-out centred; rotated footprint 13 x 30; nest result keeps the channel inside the grid) |
| e2e proof | `nix flake check --keep-going -L` | `all checks passed!`; e2e-tracefinity: PASS a finger channel is saved near the far corner, PASS nest keeps the finger channel inside the wall keep-out, PASS optimise keeps the finger channel inside the wall keep-out |
| Type check | `nix build .#tracefinity --no-link` | rc 0 |
| Gate | `nix flake check --keep-going -L` | `all checks passed!` (pre-commit, treefmt, deadnix, statix, pins); openspec validate --all --strict 10 passed |
| Live (phoenix) | pending | pending |

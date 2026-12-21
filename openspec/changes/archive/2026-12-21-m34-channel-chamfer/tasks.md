# Tasks — m34-channel-chamfer

- [x] 1.1 `stl_generator_manifold.py`: `_channel_carrier(config)`; `_make_finger_channels` uses it; the chamfer pass calls `_make_finger_hole_chamfers([*polygons, carrier], ...)`.
- [x] 1.2 `tests/test_tracefinity_channels.py`: chamfer ring, depth clamp, generated-bin volume.
- [x] 1.3 docs: usage doc, DECISIONS row, MILESTONES M34, spec delta (ADDED).
- [x] 1.4 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Backend proof | `nix build .#checks.x86_64-linux.unit-tracefinity-cutouts -L` | 21 passed (channel chamfer ring 64 x 30 mm at z 28..30.01; 4 mm override + chamfer 5 mm -> 4 mm deep, 68 mm wide; generated 2 x 2 bin: chamfer removes tool pocket chamfer + > 100 mm3 for the channel) |
| Gate | `nix flake check --keep-going` | `all checks passed!`; `openspec validate --all --strict` 10 passed |
| Live | deploy + probe | pending |
| Live | deploy + probe | pending |

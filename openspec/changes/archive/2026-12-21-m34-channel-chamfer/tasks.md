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
| Live (phoenix) | `nix flake update sporvaerk` -> 9fca6e7, `sudo nixos-rebuild switch --flake .#workstation` | service active; `/health` 200; bins unchanged (nest-probe, bahco-4130) |
| Live STL probe (channel chamfer) | temp bin 4x3 units, height 4 (wall top 28), bahco-4130 pocket + vertical 60 x 26 channel at (146, 63), cutout_chamfer 2 mm, depth 12 mm, `POST /generate` -> 417,784 B STL, z 0..28 | channel opening width at z = 25 / 26.5 / 27: 26.00 / 27.00 / 27.99 mm (want 26 / 27 / 28, 2 mm flare per mm) -> PASS; temp bin deleted |

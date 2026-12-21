# Tasks — m37-thickness-depth

- [x] 1.1 `effective_depth_override` in `services/thickness.py`; used by `_generate_bin_stl`.
- [x] 1.2 `PlacedTool.thickness_mm`; `sync_placed_tools` and `_build_bin_from_tools` copy the library tool's thickness.
- [x] 1.3 frontend: `toolDepth`, `DepthInput.defaultLabel`, the tool and cutout depth defaults, the overlay's default depth.
- [x] 1.4 tests: +3 backend (`test_tracefinity_thickness.py`), +1 `thickness.test.ts`, +2 `BinEditorToolbar.depth.test.tsx`.
- [x] 1.5 `patches/tracefinity-thickness-depth.patch` registered in `nix/tracefinity.nix`.
- [x] 1.6 docs: usage doc, DECISIONS row, MILESTONES M37, spec delta.
- [x] 1.7 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Backend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-cutouts -L` | 42 passed (39 + 3: override > thickness > None; a 9.5 mm placement in a 20 mm bin cuts its pocket to wall top - 9.5 (floor 18.5) while a thickness-less one gets 20 mm (floor 8.0); sync carries thickness_mm once, then reports unchanged) |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 28 files / 223 passed (+1 `toolDepth`: thickness 9.5 -> depth 9.5 measured, override of its own -> not measured, 2 mm -> 5, 99 mm against max 21 -> 21; +2 toolbar: `Measured 9.5 mm` chip and 9.50 placeholder, chip gone with an override and reset still returns to 9.50) |
| Gate | `nix flake check --keep-going` | `all checks passed!`; `openspec validate --all --strict` 10 passed |
| Live | deploy + probe | pending |
| Live | deploy + probe | pending |

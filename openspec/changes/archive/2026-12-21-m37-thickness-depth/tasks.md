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
| Live (phoenix) | `nix flake update sporvaerk` -> fde8447, `sudo nixos-rebuild switch --flake .#workstation` | service active; `/health` 200 |
| Live probe (temp tool + bin + sessions, all deleted) | fixture tool in a 3x4-unit bin, cutout_depth 20 mm: generated STL pocket floor at 20.0 mm -> measured the side photo -> 9.5 mm -> placement synced `thickness_mm` 9.5 -> regenerated STL pocket floor 9.5 mm (upward faces inside the pocket outline) | before 20.0 / after 9.5 -> PASS; cleanup restored the 2 user tools and 2 bins |
| Live bundle | chunk `/_next/static/chunks/0_9h95k8b3rqs.js` (HTTP 200, 71,202 B, sha256 7be5b24b82204a1a) byte-identical to the store | carries the Measured chip; backend src has `effective_depth_override` (2x) |

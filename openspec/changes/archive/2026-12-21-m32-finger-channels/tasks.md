# Tasks — m32-finger-channels

- [x] 1.1 backend schema: `BinModel.channels`, `GenerateRequest.channels`, `BinUpdateRequest.channels`.
- [x] 1.2 backend routes: update stores channels; `_generate_bin_stl` hashes them and passes them into `GenerateRequest`.
- [x] 1.3 generator: `_make_finger_channels` + call in `generate_bin`; `ScaledFingerHole` import.
- [x] 1.4 `tests/test_tracefinity_channels.py` (5 tests) in `unit-tracefinity-cutouts`.
- [x] 1.5 frontend: `CHANNELS_ID` + channel defaults, `BinData.channels`, `updateBin` payload type, BinEditor channels props + `holesFor`/`setHolesFor` routing + `handleAddChannel`, toolbar Channel button, canvas channel overlay + handles, page state/save/history/nest/optimise.
- [x] 1.6 `BinEditor.channels.test.tsx` (3 tests) in the vitest list.
- [x] 1.7 `patches/tracefinity-finger-channels.patch` registered in `nix/tracefinity.nix`.
- [x] 1.8 docs: usage doc, DECISIONS row, MILESTONES M32, spec delta.
- [x] 1.9 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 24 files / 179 tests passed (`BinEditor.channels.test.tsx` 3 tests: drag clamped at 89.4 with tools untouched; Channel adds 60 x 26 at (63, 42); Remove cutout empties only the channels) |
| Backend proof | `nix build .#checks.x86_64-linux.unit-tracefinity-cutouts -L` | 17 passed (12 cutouts + 5 channel tests: z 18..30.01 for depth 12; 60 x 26 at (-21, 21); override 6 mm; schemas carry channels) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> 831b44e, `sudo nixos-rebuild switch --flake .#workstation` | service active; `/health` 200 |
| Live bundle | bin-editor chunk `/_next/static/chunks/1-nedc1a4yhoe.js` (HTTP 200, 70,779 B) byte-identical to the store (sha256 cbc6d8c3cfea7ab7) | carries the `finger channel` tooltip / Channel button |
| Live backend | `app/services/stl_generator_manifold.py` in the running launcher has `_make_finger_channels` (2x: def + call), `schemas.py` has `channels` (3x) | `GET /api/bins/ea3b7c58-…` returns `"channels":[]` |

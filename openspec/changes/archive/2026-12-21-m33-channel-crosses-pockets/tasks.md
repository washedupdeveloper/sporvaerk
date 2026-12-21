# Tasks — m33-channel-crosses-pockets

- [x] 1.1 `BinEditor.tsx`: `othersFor(toolId)` returns `[]` for `CHANNELS_ID`; the hole drag, resize and rotate branches use it.
- [x] 1.2 `BinEditor.channels.test.tsx`: `may cross the pockets it joins — only the wall holds it`.
- [x] 1.3 `tests/test_tracefinity_channels.py`: `test_channel_and_pocket_cut_from_the_same_top_to_the_same_floor`.
- [x] 1.4 `patches/tracefinity-finger-channels.patch` regenerated.
- [x] 1.5 docs: usage doc, DECISIONS row, MILESTONES M33, spec delta (MODIFIED).
- [x] 1.6 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 24 files / 180 tests passed (`may cross the pockets it joins — only the wall holds it`: dragged left to x = 5 it lands at 36.6, inside the tool outline at 10..50; wall stop at 89.4 still holds) |
| Backend proof | `nix build .#checks.x86_64-linux.unit-tracefinity-cutouts -L` | 18 passed (17 + `test_channel_and_pocket_cut_from_the_same_top_to_the_same_floor`: both cutters span z 18..30.01 and overlap in plan) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> af920d6, `sudo nixos-rebuild switch --flake .#workstation` | service active; `/health` 200 |
| Live bundle | bin-editor chunk `/_next/static/chunks/1vep6dnsi7zhb.js` (HTTP 200, 70,732 B) byte-identical to the store (sha256 c89b6225e91d6a06) | carries `othersFor` (no tool gap for channels) |
| Live STL probe (wrenches pattern) | temp bin 12x3 units: 6 copies of bahco-2101g in 2 rows (cols x 86.6/252/417.4, rows y 32/92), channel `ch1` 484 x 26 at (252, 62), `POST /generate` -> 1,261,684 B STL, z 0..32.4 | slice at z = 25: rib between columns row 1 SOLID, channel over that rib EMPTY, pocket col 1 row 1 EMPTY, rib row 2 SOLID, channel past the last pocket end EMPTY -> PASS; temp bin deleted (bins now: nest-probe, bahco-4130) |

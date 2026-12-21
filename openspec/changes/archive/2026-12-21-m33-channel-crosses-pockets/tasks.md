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
| Live | deploy | pending |

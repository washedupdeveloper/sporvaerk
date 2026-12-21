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
| Live (phoenix) | `nix flake update sporvaerk` to 36a5331, then `sudo nixos-rebuild switch --flake .#workstation` | nixos-system-workstation-26.11.20261020.5adc508 (dnbbf8paihl8w3c1lab0bsvbqdf4ig53); service active; `/health` 200 |
| Live backend source | `grep -c` in the launcher's TRACEFINITY_BACKEND | `clamp_channels_to_wall` x3 across nesting.py and routes.py (1 and 2); `channel_half_extents` x2 in nesting.py |
| Live bundle | served `/_next/static/chunks/0pqhstj5syb9j.js` (HTTP 200, 58,684 B, sha256 06f212c0604ec740, 16 hex) | byte-identical to the chunk in the store frontend build |
| Live channel probe (temp bin probe-m40-ch, deleted) | channel at (222, 42) in a 6 x 4 grid, then `POST /api/bins/{id}/nest` and `/optimise` at padding 10 | nest: grid 5 x 4, channel (166.40, 42.00); optimise wide: grid 5 x 4, channel (166.40, 42.00); keep-out 13.6 mm held on all four walls both times; RESULT PASS |
| Cleanup | `GET /api/bins` and `GET /api/tools` after `DELETE /api/bins/50174c33-9507-42fd-a703-b9090359598e` | bins left: nest-probe only (5 x 4, 2 tools, 2 labels, 0 channels); tools bahco-2101g and bahco-4130 unchanged |

## Open

- Live label drag not clicked through in a browser: the browser input channel timed out (Input.dispatchMouseEvent and Runtime.evaluate both hung in two sessions). The label drag is proven by the jsdom test on the same patched source that built the served chunk; the channel keep-out is proven live through the API.

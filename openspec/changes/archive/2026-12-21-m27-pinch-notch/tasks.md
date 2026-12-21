# Tasks — m27-pinch-notch

- [x] 1.1 `lib/cutouts.ts`: `PINCH_NOTCH_LENGTH_MM = 44`, `PINCH_NOTCH_THICKNESS_MM = 26`.
- [x] 1.2 `ToolEditor.tsx`: `addFingerNotch` places the 44 x 26 stadium straddling the middle of the long edge (wide/square: top edge, rotation 0; tall: left edge, rotation 90), selected, Select mode; `withCutout` keeps it one centred notch on the M26 axis.
- [x] 1.3 `ToolEditorToolbar.tsx`: chip tooltip.
- [x] 1.4 tests: square-outline chip (44 x 26 at (10, 0)) and tall-outline chip (rotation 90 at (0, 20)); pill draw defaults unchanged.
- [x] 1.5 `patches/tracefinity-pinch-notch.patch` registered in `nix/tracefinity.nix`.
- [x] 1.6 docs: usage doc, DECISIONS row, MILESTONES M27, spec delta.
- [x] 1.7 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 21 files / 167 tests passed (chip: 44 x 26 at (10, 0) on a square outline; tall 20 x 40 outline -> rotation 90 at (0, 20); pill draw defaults unchanged) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> 64dfcf9, `sudo nixos-rebuild switch --flake .#workstation` (commit a3a7ac4) | service active; `/health` 200 |
| Live bundle | served chunk `/_next/static/chunks/3mb6lgakcq5oj.js` (HTTP 200, 52,394 B) byte-identical to the store's | contains `44 x 26 mm pinch notch` (the chip tooltip) |

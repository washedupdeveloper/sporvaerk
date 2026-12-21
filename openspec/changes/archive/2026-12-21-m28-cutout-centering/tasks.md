# Tasks — m28-cutout-centering

- [x] 1.1 `ToolEditor.tsx`: `withCutout` commits one cutout centred on `centreAxis` (Shift = `noAlign` keeps the spot); Mirror mode keeps its mirrored-pair behaviour.
- [x] 1.2 hole drag: moves the cutout alone, magnets its centre onto the centre line within 3 mm; no twin creation/follow/collapse outside Mirror mode; Mirror mode's partner logic (drag, resize, rotate) restored behind `mirror && axis`.
- [x] 1.3 `editHole` and `handleDeleteHole` act on a partner only while Mirror is on.
- [x] 1.4 tests updated / added: aligned pill, diagonal, sphere, rounded square; aligned off-centre drop; Shift single; one draft; move describe (moves alone, magnet at 9.5 mm, Delete removes only the selected cutout).
- [x] 1.5 `patches/tracefinity-cutout-centering.patch` registered in `nix/tracefinity.nix`.
- [x] 1.6 docs: usage doc, DECISIONS row, MILESTONES M28, spec delta (MODIFIED the M26 requirement).
- [x] 1.7 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 21 files / 166 tests passed (aligned drop at x=10 single; Shift keeps the spot; move-alone (-7, 14); magnet 9.5 -> 10; Delete removes only the selected cutout) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> ee508ee, `sudo nixos-rebuild switch --flake .#workstation` (commit 20a5c00) | service active; `/health` 200 |
| Live bundle | served chunk `/_next/static/chunks/05d0xodpqcv58.js` (HTTP 200, 52,307 B) byte-identical to the store's | carries the `noAlign` centring path (replaces the M26 twin code) |

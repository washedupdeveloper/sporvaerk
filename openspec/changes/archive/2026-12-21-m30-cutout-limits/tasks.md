# Tasks — m30-cutout-limits

- [x] 1.1 `lib/padding.ts`: `bodyPlacementIsValid(polys, others, fit, w, h, dx, dy)` and `clampBodyTranslation(polys, others, fit, w, h, from, to)` beside the single-polygon helpers.
- [x] 1.2 `lib/cutouts.ts`: `cutoutFootprint(fh)` — rotated plan-view polygon (24-gon circle, rectangle family bounding rect).
- [x] 1.3 `BinEditor.tsx`: the cutout drag clamps its footprint to the wall margin and the gap to every other tool (own outline excluded, origin-valid guard); the tool drag clamps `[outline, ...cutout footprints]`.
- [x] 1.4 tests: `BinEditor.holeDrag.test.tsx` describe `BinEditor cutout limits` — wall stop 28.6, gap stop 73, own tool not a limit, tool drag stopped by its cutout (outline 8.6 / cutout 28.6).
- [x] 1.5 `patches/tracefinity-cutout-limits.patch` registered in `nix/tracefinity.nix`.
- [x] 1.6 docs: usage doc, DECISIONS row, MILESTONES M30, spec delta.
- [x] 1.7 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 22 files / 172 tests passed (`BinEditor cutout limits` 4 tests: wall stop 28.6, gap stop 73, own tool free at (30, 40), tool drag stopped by its cutout at outline 8.6 / cutout 28.6) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> ac3e0a7, `sudo nixos-rebuild switch --flake .#workstation` (commit f5a72ad) | service active; `/health` 200 |
| Live bundle | bin-editor chunk replaced: M29 `37eh6j5te5p6w.js` (64,697 B) -> `2v0c2ynckbc9h.js` (65,179 B), served HTTP 200 and byte-identical to the store (sha256 bf806b5b44fb24b7) | carries the cutout clamp (`clampBodyTranslation` + `cutoutFootprint`) |

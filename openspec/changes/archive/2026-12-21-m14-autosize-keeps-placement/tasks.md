# Tasks — m14-autosize-keeps-placement

- [x] 1.1 `constants.ts` `requiredGridUnitsForExtent(extentMm, marginMm, halfGridBase)` sizes a grid from the layout's far extent from the bin origin plus the wall margin; 1e-6 mm slack so a tool flush against the limit adds no unit.
- [x] 1.2 `app/bins/[id]/page.tsx`: `requiredGridSize` uses the extent helper with `requiredWallMarginMm(config)`; the recentring pass is deleted (auto-size only sets the grid).
- [x] 1.3 `gridSize.test.ts` extent cases; `page.test.tsx` `keeps a hand-placed tool where it is when auto-size is on`; `page.test.tsx` added to the `unit-tracefinity-frontend` vitest list.
  prove: `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` — 12 files / 80 tests passed; the new page test fails with the recentring restored (RED).
- [x] 1.4 docs `docs/usage-tracefinity.md`, DECISIONS, MILESTONES, spec delta.
- [x] 1.5 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Root cause | read `page.tsx` auto-size block (m13) | after a drag it shifted every tool by `binW/2 - toolCx`: the released tool left the padding boundary and the others moved |
| RED | `unit-tracefinity-frontend` with the old recentring restored | `keeps a hand-placed tool where it is when auto-size is on` FAILED (saved points shifted) |
| GREEN | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 12 files, 80 tests passed |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Live (phoenix) | `nixos-rebuild switch` to sporvaerk `a635faf` | service active, `/health` 200, UI 200; served bin page chunk exists in the rebuilt `tracefinity-frontend-0.12.0` store path |

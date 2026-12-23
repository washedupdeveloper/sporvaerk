# Tasks — m46-per-tool-card

- [x] 1.1 Spec delta: the bin editor lists each placed tool on a card (thumbnail, depth field, Duplicate, Delete).
- [x] 1.2 `lib/placedTools.test.ts` (new): the duplicate lands at the padding gap, takes another direction when the right side is full, keeps clear of a blocker, carries cutouts/rotation/depth, fresh ids.
- [x] 1.3 `PlacedToolsCard.test.tsx`: thumbnail per row, Duplicate/Delete callbacks, a measured tool reads Measured not Default.
- [x] 2.1 `lib/placedTools.ts` (new): `duplicatePlacedTool`, `newPlacedToolId`.
- [x] 2.2 `PlacedToolsCard.tsx`: thumbnail, Duplicate and Delete buttons, `resolvePocketDepth` + `defaultLabel`.
- [x] 2.3 `app/bins/[id]/page.tsx`: `handleDuplicateTool` / `handleDeleteTool` through `handlePlacedToolsChange`; wired to the card.
- [x] 2.4 New patch `tracefinity-per-tool-card.patch`, last in the chain; `lib/placedTools.test.ts` added to the vitest list.
- [x] 2.5 docs `MILESTONES.md` M46.
- [x] 2.6 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 38 files / 289 passed (`lib/placedTools.test.ts` at 971, 5 tests; the 3 new page tests) |
| Typecheck | `npx tsc --noEmit` in the scratch tree | rc=0 |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 69 files / 602 tests passed |
| Patch chain | 29 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; 27 checks built; e2e all scenarios passed; openspec validate 10 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `4a6e186`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `04cb5aa`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` 200; system `pxcazri83b66lrmrsgvjdsdlfssci7iy-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served `_next/static/chunks/3upw18uvqsnun.js` (200, 74,396 B) | byte-identical to the store build; carries `placed-tool-thumb`, `Duplicate this tool`, `Delete this tool` once each |

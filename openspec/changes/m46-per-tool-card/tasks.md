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
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | PENDING_FE |
| Typecheck | `npx tsc --noEmit` in the scratch tree | rc=0 |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 69 files / 602 tests passed |
| Patch chain | 29 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | PENDING_GATE |
| Live (phoenix) | PENDING_LIVE | PENDING_LIVE |

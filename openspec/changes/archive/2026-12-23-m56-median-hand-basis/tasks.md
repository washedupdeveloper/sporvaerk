# Tasks — m56-median-hand-basis

- [x] 1.1 Spec delta: the basis names the median adult hand (50th percentile) and the glove rule.
- [x] 1.2 `recommendedCutouts.test.ts`: median figures, 50th-percentile wording, 95th-percentile note.
- [x] 1.3 `CutoutCoach.test.tsx`: the tooltip names the median thumb.
- [x] 2.1 `recommendedCutouts.ts` basis strings; `cutouts.ts` provenance comments.
- [x] 2.2 docs table + older paragraphs + the stale preset label; `DECISIONS.md` row.
- [x] 2.3 New patch `tracefinity-median-hand-basis.patch`, last in the chain.
- [x] 2.4 `MILESTONES.md` M56.
- [x] 2.5 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 50 files / 386 passed (unchanged count; assertions added) |
| Typecheck | `npx tsc --noEmit` in the scratch tree | rc=0 |
| Red proof (M55 text) | `recommendedCutouts.test.ts` + `CutoutCoach.test.tsx` on the M55 strings | 2 failed, 6 passed |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 79 files / 696 tests passed |
| Patch chain | 39 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; e2e all scenarios passed; openspec validate 9 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `928827f`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `6426f87`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` ok; system `njdg3cwkj0k63w385j3am54llawrpmwi-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served `_next/static/chunks/1m6q1jom-jt79.js` (200, 43,048 B) | byte-identical to the store build; carries `median adult hand` (×1), `median adult thumb` (×1), `median adult finger` (×2), `50th percentile` (×1) |

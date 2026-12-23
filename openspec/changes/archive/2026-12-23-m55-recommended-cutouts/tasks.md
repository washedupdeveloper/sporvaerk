# Tasks — m55-recommended-cutouts

- [x] 1.1 Spec delta: recommended sizes with the hand they fit; the first-run coach.
- [x] 1.2 `lib/recommendedCutouts.test.ts` (new, 4).
- [x] 1.3 `CutoutCoach.test.tsx` (new, 4), `ToolEditor.coach.test.tsx` (new, 4).
- [x] 1.4 `BinEditor.cutoutParams.test.tsx` +2 (renames the preset query), `ToolEditor.test.tsx` menu assertions.
- [x] 2.1 `lib/recommendedCutouts.ts`; `lib/cutouts.ts` sphere/rounded-square constants; `ToolEditor` defaults read them.
- [x] 2.2 `CutoutCoach.tsx` + render in `ToolEditor` when no cutout; `ToolEditorToolbar` menu sizes/titles/note.
- [x] 2.3 `CutoutParamFields` recommended block with `?`; `BinEditor` passes the channel recommendation.
- [x] 2.4 New patch `tracefinity-recommended-cutouts.patch`, last in the chain; three new test files in the vitest list.
- [x] 2.5 docs `docs/usage-tracefinity.md`, `MILESTONES.md` M55.
- [x] 2.6 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 50 files / 386 passed (was 47 / 372; +3 files, +14) |
| Typecheck | `npx tsc --noEmit` in the scratch tree | rc=0 |
| Red proof (unpatched) | the 5 test files on the reverted sources | 5 files failed, 48 passed |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 79 files / 696 tests passed |
| Patch chain | 38 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; e2e all scenarios passed; openspec validate 10 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `112eb6d`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `7727211`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` ok; system `33kkm176631586k4846r2wq8id1w1aki-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served `_next/static/chunks/2wnok0v2oogq0.js` (200, 62,621 B) and `_next/static/chunks/2b0zjrfqd5qu-.js` | byte-identical to the store build; the coach chunk carries `Start with a finger notch` and `Add the recommended notch`, the shared chunk carries `Use recommended`; the basis text (`95th-percentile`, `a bare hand or a work glove`) is served |

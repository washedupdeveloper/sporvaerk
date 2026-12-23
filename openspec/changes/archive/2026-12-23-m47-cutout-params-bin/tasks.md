# Tasks — m47-cutout-params-bin

- [x] 1.1 Spec delta: cutout parameters can be typed in the bin editor.
- [x] 1.2 `lib/cutouts.test.ts` +7: `resizeCutoutTyped` (centre kept, floor, rotation/corner) and `fitCutoutWithin` (valid, stops at the limit, does not grow an invalid start).
- [x] 1.3 `BinEditor.cutoutParams.test.tsx` (new): panel only with a selection; typed length applied; typed length stops at the wall keep-out.
- [x] 2.1 `lib/cutouts.ts`: `resizeCutoutTyped`, `lerpCutout`, `fitCutoutWithin`; the drag's inline bisection replaced by `fitCutoutWithin`.
- [x] 2.2 `CutoutParamFields.tsx` (new, lifted from ToolEditor); `ToolEditor.tsx` renders it, local `HoleField` removed.
- [x] 2.3 `BinEditor.tsx`: the `cutout-params` panel + `updateSelectedHole` with the same limits.
- [x] 2.4 New patch `tracefinity-cutout-params-bin.patch`, last in the chain; vitest list names the new test.
- [x] 2.5 docs `docs/usage-tracefinity.md`, `MILESTONES.md` M47.
- [x] 2.6 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 39 files / 299 passed (`BinEditor.cutoutParams.test.tsx` 3 tests at log line 981) |
| Typecheck | `npx tsc --noEmit` in the scratch tree | rc=0 (caught a `corner_radius` nullable error vitest missed) |
| Red proof (unpatched) | `pnpm exec vitest run src/components/BinEditor.cutoutParams.test.tsx` on the unpatched `BinEditor.tsx` | 3 failed |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 70 files / 612 tests passed |
| Patch chain | 30 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; 27 checks built; e2e all scenarios passed; openspec validate 10 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `6f9b0c6`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `5b62bbe`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` 200; system `5jh388prrkwzl1nsk96sfy8qzxk8h1k1-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served chunks `0awhdqmi9f2t-.js` (74,747 B) and `17jtqgya_j05d.js` / `33xvealj4zyul.js` (30,639 / 31,799 B) | all 200 and byte-identical to the store build; the first carries `cutout-params`, the other two the `Cutout length (mm)` field labels |

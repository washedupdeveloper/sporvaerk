# Tasks — m51-arrow-nudge

- [x] 1.1 Spec delta: the arrow keys nudge the selected item.
- [x] 1.2 `lib/nudge.test.ts` (new, 5): full step, wall keep-out, padding gap, invalid-start tool free, cutout pulled back to the wall.
- [x] 1.3 `BinEditor.nudge.test.tsx` (new, 7): tool 1 mm with cutout, Shift 10 mm, wall stop, cutout alone, label, nothing selected, list names the keys.
- [x] 1.4 `lib/shortcuts.test.ts` +4: arrows ±Shift, `nudgeStep`, modified arrows null, table entries labelled.
- [x] 2.1 `lib/nudge.ts` (new) `clampNudge`; `BinEditor` drag clamps routed through it.
- [x] 2.2 `BinEditor.nudgeSelection` + shortcut switch cases; `lib/shortcuts.ts` entries, `matchShortcut`, `nudgeStep`.
- [x] 2.3 New patch `tracefinity-arrow-nudge.patch`, last in the chain; both new test files in the vitest list.
- [x] 2.4 docs `docs/usage-tracefinity.md`, `MILESTONES.md` M51.
- [x] 2.5 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 46 files / 353 passed (`nudge.test.ts` 5, `BinEditor.nudge.test.tsx` 7, `shortcuts.test.ts` +4) |
| Typecheck | `npx tsc --noEmit` in the scratch tree | rc=0 |
| Red proof (unpatched) | the 3 test files on the reverted `BinEditor.tsx` + `shortcuts.ts` | 9 failed, 18 passed |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 75 files / 663 tests passed |
| Patch chain | 34 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; 28 checks built; e2e all scenarios passed; openspec validate 10 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `f4f62dc`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `8d4089c`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` ok; system `5lph65xc24na2i6n6mhn0zf0iisk88d6-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served `_next/static/chunks/3t-q1kcwpbvkq.js` (200, 40,400 B) | byte-identical to the store build; carries `Nudge left`, `Nudge right`, `Nudge up`, `Nudge down` once each |

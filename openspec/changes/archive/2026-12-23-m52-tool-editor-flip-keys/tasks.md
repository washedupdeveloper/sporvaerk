# Tasks — m52-tool-editor-flip-keys

- [x] 1.1 Spec delta: outline-transform keys; finger notch discoverable + printable preset.
- [x] 1.2 `lib/shortcuts.test.ts` +2: Shift+H/V/A mapping, labels and table rows.
- [x] 1.3 `ToolEditor.shortcuts.test.tsx` +4: flips, auto-orient, no-handler case, aria-keyshortcuts.
- [x] 1.4 `ToolEditor.test.tsx`: the menu lists the finger notch and the anywhere note.
- [x] 1.5 `BinEditor.cutoutParams.test.tsx` +1: the preset sets 40 × 24 · radius 20.
- [x] 2.1 `lib/shortcuts.ts` ids/rows/Shift branch; `ToolEditor.tsx` key cases.
- [x] 2.2 `ToolEditorToolbar.tsx`: aria-keyshortcuts/titles, menu entry, note.
- [x] 2.3 `CutoutParamFields.tsx`: Printable notch preset for pills.
- [x] 2.4 New patch `tracefinity-tool-editor-flip-keys.patch`, last in the chain.
- [x] 2.5 docs `docs/usage-tracefinity.md`, `MILESTONES.md` M52.
- [x] 2.6 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 46 files / 360 passed (was 46 / 353; +7) |
| Typecheck | `npx tsc --noEmit` in the scratch tree | rc=0 |
| Red proof (unpatched) | 4 test files on the reverted sources | 7 failed, 73 passed |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 75 files / 670 tests passed |
| Patch chain | 35 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; e2e all scenarios passed; openspec validate 10 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `4a732ff`, `sudo nixos-rebuild switch --flake .#workstation`, `systemctl is-active sporvaerk-tracefinity` | active; `/health` ok; system `yfq61i2absjhjrhs6jlaipzx9v2lc125-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served `_next/static/chunks/2_1s93hrurwev.js` (200, 41,365 B) | byte-identical to the store build; carries `Printable notch` |

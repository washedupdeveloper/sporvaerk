# Tasks — m49-tool-editor-shortcuts

- [x] 1.1 Spec delta: tool editor shortcuts; history keys answer Ctrl+Y and ignore text fields.
- [x] 1.2 `lib/shortcuts.test.ts` +4: `matchToolShortcut` modes/cutouts, edit keys, Ctrl/Cmd combos null, every tool entry labelled.
- [x] 1.3 `ToolEditor.shortcuts.test.tsx` (new, 9): V/A/X modes, P/Q/O/N cutouts, R/Shift+R, G, Delete cutout, Esc, `?` list, button hints + keyboard button, typed keys ignored.
- [x] 1.4 `hooks/__tests__/useHistory.test.ts` +2: Ctrl+Y redo; Ctrl+Z in a field does not undo.
- [x] 2.1 `lib/shortcuts.ts` tool table + `matchToolShortcut`; shared `Kbd`; `ShortcutsDialog` table prop.
- [x] 2.2 `ToolEditor.tsx` listener + dialog; `ToolEditorToolbar.tsx` hints + keyboard button.
- [x] 2.3 `hooks/useHistory.ts` typing guard + Ctrl+Y; bin page Ctrl+Y alias.
- [x] 2.4 New patch `tracefinity-tool-editor-shortcuts.patch`, last in the chain; both new test files in the vitest list.
- [x] 2.5 docs `docs/usage-tracefinity.md`, `MILESTONES.md` M49.
- [x] 2.6 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 43 files / 333 passed (`ToolEditor.shortcuts.test.tsx` 9, `lib/shortcuts.test.ts` +4, `useHistory.test.ts` +2) |
| Typecheck | `npx tsc --noEmit` in the scratch tree | rc=0 |
| Red proof (unpatched) | the 3 new/changed test files on the reverted sources | 15 failed (9 + 4 + 2), pre-existing pass |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 73 files / 645 tests passed |
| Patch chain | 32 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; 28 checks built; e2e all scenarios passed; openspec validate 10 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `d5707cc`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `ac3641d`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` 200; system `bjsvazm4d5flbkxmh2378djr70d24ryz-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served `_next/static/chunks/32mqc23bvg_1a.js` (200, 59,335 B) | byte-identical to the store build; carries `Select and drag vertices / cutouts · V` once, `aria-keyshortcuts` 13× |

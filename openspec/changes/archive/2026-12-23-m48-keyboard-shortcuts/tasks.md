# Tasks — m48-keyboard-shortcuts

- [x] 1.1 Spec delta: the bin editor has keyboard shortcuts, shown on its buttons.
- [x] 1.2 `lib/shortcuts.test.ts` (new, 7): matcher per key group, unknown/Alt ignored, every entry labelled, typing-target check.
- [x] 1.3 `BinEditor.shortcuts.test.tsx` (new, 11): T/V tool switch, Backspace deletes only the selected cutout, Delete the tool, Esc deselects, R/Shift+R turns, Ctrl+D duplicate, G snap, C channel, `?` open / Esc close, button kbd chips + keyboard button, typed keys ignored.
- [x] 2.1 `lib/shortcuts.ts` (new) + `components/ShortcutsDialog.tsx` (new).
- [x] 2.2 `BinEditor.tsx`: listener via `matchShortcut`, one handler per action, `onDuplicateTool`, Esc/`?`; `onShowShortcuts` to the toolbar.
- [x] 2.3 `BinEditorToolbar.tsx`: `Kbd` chip per shortcut-bearing button, `aria-keyshortcuts`, title `· <key>`, Keyboard button; `page.tsx` passes `onDuplicateTool={handleDuplicateTool}`.
- [x] 2.4 New patch `tracefinity-keyboard-shortcuts.patch`, last in the chain; both new test files in the vitest list.
- [x] 2.5 docs `docs/usage-tracefinity.md`, `MILESTONES.md` M48.
- [x] 2.6 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 41 files / 317 passed (`BinEditor.shortcuts.test.tsx` 11 tests, `lib/shortcuts.test.ts` 7) |
| Typecheck | `npx tsc --noEmit` in the scratch tree | rc=0 |
| Red proof (unpatched) | `pnpm exec vitest run src/components/BinEditor.shortcuts.test.tsx` on the unpatched editor | 9 failed, 2 passed (the hint/channel tests need the same patch) |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 72 files / 630 tests passed |
| Patch chain | 31 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; 27 checks built; e2e all scenarios passed; openspec validate 10 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `6e3da55`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `95d3514`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` 200; system `fr09pl7k6lr3w8bd36icmxha5fpncvzn-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served `_next/static/chunks/3lvosej9tc6kk.js` (200, 81,692 B) | byte-identical to the store build; carries `shortcuts-dialog` once, `aria-keyshortcuts` 10×, `Delete selection` once |

# Tasks — m54-help-tips-fluid-layout

- [x] 1.1 Spec delta: "?" explainers; widths follow the window.
- [x] 1.2 `HelpTip.test.tsx` (new, 2): named trigger, tooltip text, hover/focus reveal.
- [x] 1.3 `FlowStrip.test.tsx` +1, `bins/[id]/page.test.tsx` +1 (+ width assertion), `tools/[id]/page.test.tsx` +1, `ToolEditor.shortcuts.test.tsx` +1, `BinConfigurator.depth.test.tsx` switch query.
- [x] 2.1 `HelpTip.tsx`; BinConfigurator uses it; toggles become switches.
- [x] 2.2 "?" in the Dimensions rows, the 3D header and the flow strip.
- [x] 2.3 `globals.css` variables; tool page columns, ToolEditor band, bin sidebar; `100dvh` on the tool and trace pages.
- [x] 2.4 New patch `tracefinity-help-tips-fluid-layout.patch`, last in the chain; `HelpTip.test.tsx` in the vitest list.
- [x] 2.5 docs `docs/usage-tracefinity.md`, `MILESTONES.md` M54.
- [x] 2.6 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 47 files / 372 passed (was 46 / 366; +6) |
| Typecheck | `npx tsc --noEmit` in the scratch tree | rc=0 |
| Red proof (unpatched) | 6 test files on the reverted sources | 7 failed, 33 passed |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 77 files / 682 tests passed |
| Patch chain | 37 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; e2e all scenarios passed; openspec validate 10 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `d618443`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `a2e03de`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` ok; system `9rl0pvdmlnp4m93k5v1rpsr6jsi3aw40-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served `_next/static/chunks/2jsao51nt1l4h.js` (200, 81,410 B) and `_next/static/chunks/24z2on4eyjvp2.css` | both byte-identical to the store build; the chunk carries `Seven millimetres per height unit` and `bin-sidebar-w`; the CSS carries `--tool-left-col`, `--tool-right-col`, `--bin-sidebar-w`, `100dvh` |

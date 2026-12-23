# Tasks — m50-panel-column

- [x] 1.1 Spec delta: floating panels on the tool editor page stack in columns.
- [x] 1.2 `app/tools/[id]/page.test.tsx` +2: the left/right columns and what they hold; the selected cutout panel is portaled into the right column after Side profile.
- [x] 2.1 `app/tools/[id]/page.tsx`: two flex columns; the right column's slot element held in state and passed to the editor as `rightPanelHost`.
- [x] 2.2 `ToolEditor.tsx`: `rightPanelHost` prop + `createPortal` of the cutout parameter panel; the toolbar band reserves the right column (`right-[268px]`).
- [x] 2.3 New patch `tracefinity-panel-column.patch`, last in the chain; `app/tools/[id]/page.test.tsx` added to the vitest list.
- [x] 2.4 docs `docs/usage-tracefinity.md`, `MILESTONES.md` M50.
- [x] 2.5 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 44 files / 337 passed (`app/tools/[id]/page.test.tsx` 4 tests, +2 new) |
| Typecheck | `npx tsc --noEmit` in the scratch tree | rc=0 |
| Red proof (unpatched) | `pnpm exec vitest run 'src/app/tools/[id]/page.test.tsx'` on the unpatched page | 2 failed, 2 passed |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 73 files / 647 tests passed |
| Patch chain | 33 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; 28 checks built; e2e all scenarios passed; openspec validate 10 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `a98d151`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `fba77bc`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` 200; system `9gazqvlynmxd4zwnyvr6cnpv939pc9bn-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served `_next/static/chunks/32v12ay3taq01.js` (200, 59,776 B) | byte-identical to the store build; carries `editor-left-column`, `editor-right-column`, `editor-panel-slot`, `cutout-params` once each |

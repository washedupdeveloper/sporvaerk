# Tasks — m53-bin-sidebar-flow

- [x] 1.1 Spec delta: collapsible sidebar + screen-driven layout; the flow strip names the next action.
- [x] 1.2 `FlowStrip.test.tsx` +3: the hint text in three states.
- [x] 1.3 `bins/[id]/page.test.tsx` +3: collapse/remember, start collapsed, preview stacks.
- [x] 2.1 `bins/[id]/page.tsx`: 280 px sidebar + rail toggle + localStorage; `100dvh`; `flex-col lg:flex-row`; 3D empty-state copy.
- [x] 2.2 `FlowStrip.tsx`: `nextAction` + `flow-next`.
- [x] 2.3 New patch `tracefinity-bin-sidebar-flow.patch`, last in the chain.
- [x] 2.4 docs `docs/usage-tracefinity.md`, `MILESTONES.md` M53.
- [x] 2.5 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 46 files / 366 passed (was 46 / 360; +6) |
| Typecheck | `npx tsc --noEmit` in the scratch tree | rc=0 |
| Red proof (unpatched) | the 2 test files on the reverted sources | 6 failed, 9 passed |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 76 files / 676 tests passed |
| Patch chain | 36 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; e2e all scenarios passed; openspec validate 10 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `b0f1cb4`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `018c783`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` ok; system `jr4a8lfd5li9cxzznv062v00d4bd11hb-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served `_next/static/chunks/0oa5bomxw4301.js` (200, 80,407 B) | byte-identical to the store build; carries `Bin settings`, `Collapse sidebar`, `flow-next`, `Next: `, `100dvh` |

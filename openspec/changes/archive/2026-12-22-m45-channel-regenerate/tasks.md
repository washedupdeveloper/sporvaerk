# Tasks — m45-channel-regenerate

- [x] 1.1 Spec delta: a channel edit regenerates the bin (adding, dragging, removing).
- [x] 1.2 `app/bins/[id]/page.channels.test.tsx` (new): adding a channel regenerates the STL; dragging one does; removing the last one does.
- [x] 2.1 `app/bins/[id]/page.tsx`: `channels` in `generationKey` and its memo deps, and in the 1 s regenerate effect's deps.
- [x] 2.2 New patch `tracefinity-channel-regenerate.patch`, last in the chain; the test path added to the vitest list in `nix/tracefinity.nix`.
- [x] 2.3 docs `MILESTONES.md` M45.
- [x] 2.4 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 37 files / 279 passed, `app/bins/[id]/page.channels.test.tsx` 3 tests |
| Red proof (unpatched) | `pnpm exec vitest run "src/app/bins/[id]/page.channels.test.tsx"` on the unpatched `page.tsx` | 3 tests failed (no `generateBinStl` call after add, drag, remove) |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 68 files / 592 tests passed |
| Patch chain | 28 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; 27 checks built; e2e all scenarios passed; openspec validate 10 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `8c313bb`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `684e5c6`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` 200; system `cyvi06p8wpraz4519vwr8q4nm0qf7d33-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served `_next/static/chunks/2-qaxiw4mfe6v.js` (200, 71,509 B) | byte-identical to the store build; the generation key reads `JSON.stringify({placedTools:u,channels:b,config:k,textLabels:f,...})` |

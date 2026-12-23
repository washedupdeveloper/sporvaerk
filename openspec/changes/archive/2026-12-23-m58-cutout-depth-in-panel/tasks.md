# Tasks — m58-cutout-depth-in-panel

- [x] 1.1 Spec delta: the cutout depth sits with the cutout's typed parameters.
- [x] 1.2 Frontend tests `BinEditor.cutoutParams.test.tsx` (+5) and the toolbar tests updated.
- [x] 2.1 `CutoutParamFields.tsx`: optional `depth` prop + `DepthInput` in the grid.
- [x] 2.2 `BinEditor.tsx`: pass `depth` for a selected cutout; `BinEditorToolbar.tsx`: drop the
  depth row and its two props.
- [x] 2.3 New patch `tracefinity-cutout-depth-panel.patch`, last in the chain.
- [x] 2.4 docs line, `MILESTONES.md` M58.
- [x] 2.5 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit | `pnpm exec vitest run` in the scratch tree | 79 files / 706 passed (was 701) |
| Typecheck | `pnpm exec tsc --noEmit` | rc=0 |
| Nix frontend check | `unit-tracefinity-frontend` in `nix flake check` | 51 files / 401 passed (was 394) |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; openspec validate 11 passed, 0 failed |
| Live (phoenix) | `nix flake update sporvaerk` to `b2d61da`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `6f2079c`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` 200 `{"status":"ok"}`; system `5bgfn08ypj7vf8wxjz7vn5mli3x53cww-nixos-system-workstation-26.11.20261020.5adc508` |

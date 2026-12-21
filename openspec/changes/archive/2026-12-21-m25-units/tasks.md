# Tasks — m25-units

- [x] 1.1 NEW `lib/units.ts` (mm↔in at 25.4, `formatLength`, `formatSize`, localStorage `sporvaerk.units`, `sporvaerk:units` event) + `hooks/useLengthUnit.ts` + `components/UnitToggle.tsx`.
- [x] 1.2 `app/bins/[id]/page.tsx`: toggle beside the Dimensions heading; Width/Depth/Height/padding-wall through `formatLength`; footer bin size through `formatSize`.
- [x] 1.3 tests: `lib/units.test.ts` (4), `components/UnitToggle.test.tsx` (2); nix vitest list updated.
- [x] 1.4 `patches/tracefinity-units.patch` registered in `nix/tracefinity.nix`.
- [x] 1.5 docs: usage doc, DECISIONS row, MILESTONES M25, spec delta.
- [x] 1.6 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 21 files / 159 tests passed (`units.test.ts` 4 + `UnitToggle.test.tsx` 2; page.test.tsx 4 still green) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> 7d8bd21, `sudo nixos-rebuild switch --flake .#workstation` (commit d819b1e) | service active; `/health` 200 |
| Live toggle (browser, bin `bahco-4130`) | clicked `in` | pressing `in` -> `[mm false, in true]`, storage `in`; Dimensions `Width 6.61 in | Depth 4.96 in | Height 1.00 in | Padding 0.00 in · wall 0.10 in`, footer `4x3 Grid (6.61 x 4.96 in)`; back to `mm` restores `168 mm`, `4x3 Grid (168 x 126 mm)` |

# Tasks — m23-flow-strip

- [x] 1.1 NEW `components/FlowStrip.tsx`: Tools › Layout › 3D › Export, `data-state` done/current/pending, `aria-current="step"` on the current one.
- [x] 1.2 `app/bins/[id]/page.tsx`: thin bar above the library strip wired to `placedTools.length`, `!!stlUrl`, `hasExports`.
- [x] 1.3 tests: `FlowStrip.test.tsx` (3 states); nix vitest list updated.
- [x] 1.4 `patches/tracefinity-flow-strip.patch` registered in `nix/tracefinity.nix`.
- [x] 1.5 docs: usage doc, DECISIONS row, MILESTONES M23, spec delta.
- [x] 1.6 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 18 files / 149 tests passed (`FlowStrip.test.tsx` 3 tests: Tools current / Layout current / Export current with `data-state` + `aria-current`) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks, incl. `e2e-tracefinity` build after `!!hasExports`); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> a7ee4a7, `sudo nixos-rebuild switch --flake .#workstation` (commit 6628984) | service active; `/health` 200 |
| Live strip (browser, bin `bahco-4130` with its STL) | `[data-testid=flow-strip]` on the bin page | Tools done, Layout done, 3D done, Export current (`aria-current=step`) |

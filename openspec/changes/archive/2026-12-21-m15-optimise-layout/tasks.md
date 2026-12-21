# Tasks — m15-optimise-layout

- [x] 1.1 `backend/app/services/nesting.py`: `optimise_placed_tools` scans candidate grids (cells, perimeter, `grid_x`, `grid_y`) for `wide`/`tall`, tests each with a bounded bottom-left backtracking packer on the constraint shape (cut pocket united with outline grown by clearance) inside the box with `AUTOSIZE_MARGIN_MM`, and falls back to the nest layout (turned if needed) when the budget runs out or nothing fits.
- [x] 1.2 `backend/app/api/routes.py`: `_layout_inputs` / `_apply_layout` shared by `/nest` and `POST /api/bins/{id}/optimise`; `NestBinRequest.orientation: Literal["wide", "tall"] | None` in `models/schemas.py`.
- [x] 1.3 `frontend`: `optimiseBin(binId, padding, orientation)` in `lib/api.ts`; Wide/Tall toggle + **Optimise layout** button in `BinConfigurator`; `handleOptimise` in `app/bins/[id]/page.tsx`; the m14 page test reads the save that carries its layout (a late save from the test above had landed in `calls[0]`).
- [x] 1.4 tests: 8 new cases in `tests/test_tracefinity_nesting.py`; `src/components/BinConfigurator.optimise.test.tsx` added to the vitest list in `nix/tracefinity.nix`; `tracefinity-surface` greps `Optimise layout`; e2e block in `tests/e2e-tracefinity.py`.
- [x] 1.5 docs `docs/usage-tracefinity.md`, DECISIONS D25, MILESTONES M15, spec delta.
- [x] 1.6 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Backend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-nesting -L` | 21 passed (8 new: smaller container 16→15 cells, orientation, padding rib and wall, determinism, half-grid snapping, fallback at `node_budget=0`, unknown orientation, schema orientation) |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 13 files / 83 tests passed (4x `--rebuild` stable); new `BinConfigurator.optimise.test.tsx` 3 tests |
| Surface proof | `nix build .#checks.x86_64-linux.tracefinity-surface -L` | PASS, message names optimise layout shipped |
| e2e proof | `nix build .#checks.x86_64-linux.e2e-tracefinity -L` | all scenarios passed: optimise wide 4x4 (16 cells) vs nest 4x4, tall same cells, padding gap 2.45 mm, deterministic, 400 on empty |
| Optimiser vs nest on the real pair | `/tmp/m15_check.py` (live `/api/tools` points) | c1/p0: 4x3 wide ↔ 3x4 tall (12); c1/p2: 5x3 ↔ 3x5 (15); c5/p5: 5x4 ↔ 4x5 (20); `layout_violations == []` in all |
| Synthetic 3-tool case | `/tmp/m15_check.py` | nest 4x4 (16 cells) vs optimise 5x3 (15 cells wide / 3x5 tall) |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Live (phoenix) | `nix flake update sporvaerk` -> 82fd282, `sudo nixos-rebuild switch --flake .#workstation` (commit a9fb7d4) | service active, `/health` 200, UI 200 |
| Live bundle | grep the launcher's frontend store path (`xmsfihnrbb...-tracefinity-frontend-0.12.0`) and serve the chunks | `Optimise layout` and `Container orientation` in chunks `000bypnz5hx9l.js` and `0mrm5cc4pq5sl.js` (HTTP 200, 24 KB / 47 KB) |
| Live optimise on the real pair | probe bin with bahco-4130 + bahco-2101g (clearance 1): `POST /api/bins/{id}/optimise` at padding 0 / 2 / 5, wide then tall | wide 4x3, 5x3, 6x3 (12 / 15 / 18 cells), tall 3x4, 3x5, 3x6; quarter-turn rotations [0,180] / [270,90]; `nest_padding` stored; empty bin -> 400 `bin has no tools placed`; probe deleted |

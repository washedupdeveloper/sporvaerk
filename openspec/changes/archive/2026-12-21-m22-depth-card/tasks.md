# Tasks — m22-depth-card

- [x] 1.1 `BinEditorToolbar.tsx`: export `DepthInput`; `Default` chip when null (title names the inherited depth), reset-arrow button with aria-label `Reset depth to the bin default (<mm> mm)` when set; applies to the selected tool and the selected hole.
- [x] 1.2 NEW `components/PlacedToolsCard.tsx` (per-tool rows with name + `DepthInput`, empty state) and the `page.tsx` sidebar wiring (`handleToolDepthOverride`).
- [x] 1.3 tests: `PlacedToolsCard.test.tsx` (4), `BinEditorToolbar.depth.test.tsx` (+1); nix vitest list updated.
- [x] 1.4 `patches/tracefinity-depth-card.patch` registered in `nix/tracefinity.nix`.
- [x] 1.5 docs: usage doc, DECISIONS rows, MILESTONES M22, spec delta.
- [x] 1.6 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 17 files / 146 tests passed (`PlacedToolsCard.test.tsx` 4 tests; `BinEditorToolbar.depth.test.tsx` +1 Default/reset case; ToolEditor 39) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks); `openspec validate --all --strict` 10 passed |
| Live | deploy | pending |

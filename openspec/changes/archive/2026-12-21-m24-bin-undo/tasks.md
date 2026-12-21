# Tasks — m24-bin-undo

- [x] 1.1 NEW `hooks/useBinHistory.ts`: snapshot history with commit / beginDrag / endDrag / undo / redo / reset, `canUndo` / `canRedo`, `MAX_HISTORY` cap, deferred commits during a drag.
- [x] 1.2 `app/bins/[id]/page.tsx`: history over `{ placedTools, textLabels, config }`; commits from placed-tools, text-label, Add tool, Nest, Optimise; reset on load; Undo/Redo buttons beside the flow strip; Ctrl+Z / Ctrl+Shift+Z outside text fields.
- [x] 1.3 tests: `hooks/useBinHistory.test.ts` (4 tests); nix vitest list updated.
- [x] 1.4 `patches/tracefinity-bin-undo.patch` registered in `nix/tracefinity.nix`.
- [x] 1.5 docs: usage doc, DECISIONS row, MILESTONES M24, spec delta.
- [x] 1.6 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 19 files / 153 tests passed (`useBinHistory.test.ts` 4 tests: undo/redo walk, one entry per drag, drop redo branch, reset; page.test.tsx 4 still green) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> 3b3f0a5, `sudo nixos-rebuild switch --flake .#workstation` | service active; `/health` 200; bin page shows Undo/Redo beside the flow strip, both disabled on a fresh load — measured in the browser: `[Undo, disabled=true, "Undo (Ctrl+Z)"]`, `[Redo, disabled=true, "Redo (Ctrl+Shift+Z)"]` |

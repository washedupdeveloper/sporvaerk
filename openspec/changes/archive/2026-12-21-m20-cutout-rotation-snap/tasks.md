# Tasks — m20-cutout-rotation-snap

- [x] 1.1 `frontend/src/components/ToolEditor.tsx`: rotate-hole drag uses `snapRotationDegrees` (7 degree window), Shift frees it; the pill draw passes `{ snapAngle: !e.shiftKey }`.
- [x] 1.2 `frontend/src/lib/cutouts.ts`: `cutoutFromDrag(..., opts)`, pill rotation snapped with `snapQuarterTurn`, normalised; unchanged outside the window.
- [x] 1.3 tests: `cutouts.test.ts` snapping describe; `ToolEditor.test.tsx` rotate-handle snap + shift-free.
- [x] 1.4 `patches/tracefinity-cutout-snap.patch` after the cutout-params patch in `nix/tracefinity.nix`.
- [x] 1.5 docs: usage doc paragraph, DECISIONS row, MILESTONES M20, spec delta, `docs/research/tooltrace-ux-notes.md`.
- [x] 1.6 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 15 files / 138 tests passed (ToolEditor 38 tests: rotate-handle snap 88->90, shift-free 88; `cutouts.test.ts` quarter-turn snapping describe) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks); `openspec validate --all --strict` 9 passed |
| Live | deploy | pending |

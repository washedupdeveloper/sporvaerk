# Tasks — m31-bin-cutout-handles

- [x] 1.1 `BinEditorCanvas.tsx`: selected-cutout handles (4 corner grips + rotate handle for rectangles; edge grip + square rotate handle), `data-testid` for both handle kinds, props `onHoleResizeMouseDown` / `onHoleRotateMouseDown`.
- [x] 1.2 `BinEditor.tsx`: drag states `hole-resize` / `hole-rotate`, `handleHoleResizeMouseDown` (opposite corner pinned), `handleHoleRotateMouseDown`, move branches (resize via `resizeRectCutout`/`resizeRoundCutout` with limit lerp; rotate via `snapRotationDegrees` with invalid turns refused).
- [x] 1.3 NEW `BinEditor.cutoutHandles.test.tsx` (4 tests); nix vitest list updated.
- [x] 1.4 `patches/tracefinity-bin-cutout-handles.patch` registered in `nix/tracefinity.nix`.
- [x] 1.5 docs: usage doc, DECISIONS row, MILESTONES M31, spec delta.
- [x] 1.6 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 23 files / 176 tests passed (`BinEditor.cutoutHandles.test.tsx` 4 tests: rotate handle -> 90; corner grip (52,53)->(62,63) -> 54 x 36 at (35,45); resize clamped at width 87 / right edge 95; turn refused at the wall) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> df76015, `sudo nixos-rebuild switch --flake .#workstation` (commit 2edf8ae) | service active; `/health` 200 |
| Live bundle | bin-editor chunk replaced: M30 `2v0c2ynckbc9h.js` (65,179 B) -> `2zd43d52x6hll.js` (69,478 B), served HTTP 200 and byte-identical to the store (sha256 ea8f78a8efc2e1da) | carries `cutout-resize-handle` / `cutout-rotate-handle` |

# Tasks — m29-bin-independent-cutouts

- [x] 1.1 `BinEditor.tsx`: `handleHoleMouseDown` (select + start a `hole` drag), the `hole` move branch (that hole's x/y only, `snapToGrid`, no padding clamp), `handleDeleteHole` (drops the selected cutout), `onHoleMouseDown` wired to the canvas, `onRemoveHole` to the toolbar.
- [x] 1.2 `BinEditorCanvas.tsx`: `onHoleClick` → `onHoleMouseDown`.
- [x] 1.3 `BinEditorToolbar.tsx`: optional `onRemoveHole` → Remove cutout button in the selected-cutout row.
- [x] 1.4 NEW `BinEditor.holeDrag.test.tsx` (drag one cutout; remove only the selected cutout); nix vitest list updated.
- [x] 1.5 `patches/tracefinity-bin-independent-cutouts.patch` registered in `nix/tracefinity.nix`.
- [x] 1.6 docs: usage doc, DECISIONS row, MILESTONES M29, spec delta.
- [x] 1.7 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 22 files / 168 tests passed (`BinEditor.holeDrag.test.tsx` 2 tests: h1 60,40 -> 70,45 with h2 and the outline unchanged; Remove cutout leaves only the tool) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> 4dd570e, `sudo nixos-rebuild switch --flake .#workstation` (commit 3b10494) | service active; `/health` 200 |
| Live bundle | served chunk `/_next/static/chunks/37eh6j5te5p6w.js` (HTTP 200, 64,697 B) byte-identical to the store's | carries the `Remove cutout` button and the hole drag (`type: 'hole'` move branch) |

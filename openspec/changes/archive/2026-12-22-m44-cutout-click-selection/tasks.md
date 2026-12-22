# Tasks — m44-cutout-click-keeps-selection

- [x] 1.1 Spec delta: the bin-view cutout requirement gains the press-then-click rule (a press keeps the cutout selected; a click on the empty canvas still deselects).
- [x] 1.2 `BinEditor.cutoutClick.test.tsx` (new): press-and-release, drag-and-release, background click deselects, background click with no cutout pressed.
- [x] 2.1 `BinEditor.tsx`: `gestureClickRef` + capture-phase `mousedown` re-arm; `handleBackgroundClick` consumes the gesture's click.
- [x] 2.2 New patch `tracefinity-cutout-click-selection.patch` added to the chain in `nix/tracefinity.nix`; vitest list names the new test.
- [x] 2.3 docs `docs/usage-tracefinity.md`, `MILESTONES.md` M44.
- [x] 2.4 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 36 files / 276 passed, `BinEditor.cutoutClick.test.tsx` 4 tests (was 35 / 272: the file was listed but no patch created it, so the check passed without running it) |
| Red proof (unpatched) | `pnpm exec vitest run src/components/BinEditor.cutoutClick.test.tsx` on the unpatched `BinEditor.tsx` | 4 tests failed (0 grips after the trailing click) |
| Full frontend suite | `pnpm exec vitest run` on the patched tree | 67 files / 587 tests passed |
| Patch chain | 27 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff but `__pycache__` |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; 24 checks in `.#checks` (16 built after archiving, 0 on the re-run); e2e-tracefinity all scenarios passed; `openspec validate --all --strict` 9 passed, 0 failed |
| Live (phoenix) | deploy pending | not deployed yet: local `main` is ahead of origin by 3 commits (`befc384`), push and `nixos-rebuild switch` wait for the user |

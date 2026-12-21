# Tasks — m38-core-dedupe

- [x] 1.1 `lib/imageEditor.ts` (pure helpers) + `lib/imageEditor.test.ts`.
- [x] 1.2 `components/ImageHandleEditor.tsx`; `PaperCornerEditor` and `ReferenceScaleEditor` rewritten as wrappers.
- [x] 1.3 `lib/pocketDepth.ts` (`clampPocketDepth`, `resolvePocketDepth`) + test; inline clamps replaced; `toolDepth` removed from `lib/thickness.ts`.
- [x] 1.4 `clampTranslation` delegates to `clampBodyTranslation`.
- [x] 1.5 backend `_hole_outline_cs` used by the cutter and the chamfer; `tests/test_tracefinity_core.py`.
- [x] 1.6 `patches/tracefinity-core-dedupe.patch` registered in `nix/tracefinity.nix`; nix test lists updated.
- [x] 1.7 docs, MILESTONES M38, spec delta.
- [x] 1.8 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 30 files / 231 passed (+7 `imageEditor.test.ts`, +2 `pocketDepth.test.ts`, -1 moved `toolDepth`); the existing padding, cutout-limit, handle, depth and trace-page suites unchanged |
| Backend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-cutouts -L` | 45 passed (+3 `test_tracefinity_core.py`: outline helper knows 5 flat shapes and no round one, centred and rotated 90 deg swaps 40 x 20, cutter 40 x 20 vs chamfer 44 x 24 at 2 mm); stadium/channel/cutout geometry tests unchanged |
| Type check | `nix build .#tracefinity --no-link` | rc 0 (Next build over the rewritten editors) |
| Gate | `nix flake check --keep-going` | `all checks passed!`; `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> 276e07f, `sudo nixos-rebuild switch --flake .#workstation` | service active; `/health` 200; tools bahco-2101g, bahco-4130 and bins nest-probe, bahco-4130 unchanged |
| Live probe (reference flow after the refactor, temp session deleted) | fixture upload -> `POST /reference` 1174 px = 210 mm -> 0.17888 mm/px -> isnet trace -> 95.5 x 137.6 mm (truth 96 x 138); 2 px pair 400 | RESULT PASS |
| Live bundle | chunk `/_next/static/chunks/0w21bxnia1uo8.js` (HTTP 200, 23,045 B, sha256 d59a1c32e6b8a7b6) byte-identical to the store, carries `reference-handle-` | backend src `_hole_outline_cs` (3x) |

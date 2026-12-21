# Tasks — m21-editor-chips

- [x] 1.1 `BinConfigurator.tsx`: `CLEARANCE_PRESETS` (Snug 0.5 / Standard 1.0 / Loose 2.0 / Roomy 3.0) as chips under the Clearance slider, `aria-pressed` match, mm + hint in the title, click updates `cutout_clearance`.
- [x] 1.2 `ToolEditor.tsx` + `ToolEditorToolbar.tsx`: Finger notch toolbar chip → `addFingerNotch` (40 x 24 mm stadium at the bounding-box centre, selected, Select mode, one history step); Cutout menu Pill entry reads 40x24mm.
- [x] 1.3 tests: `BinConfigurator.clearance.test.tsx` (2 tests), `ToolEditor.test.tsx` notch test; nix vitest list updated.
- [x] 1.4 `patches/tracefinity-editor-chips.patch` registered in `nix/tracefinity.nix`.
- [x] 1.5 docs: usage doc, DECISIONS rows, MILESTONES M21, spec delta.
- [x] 1.6 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 16 files / 141 tests passed (`BinConfigurator.clearance.test.tsx` 2 tests; `ToolEditor.test.tsx` notch 40 x 24 at (10, 10), panel Length 40) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> f67e975, `sudo nixos-rebuild switch --flake .#workstation` (commit d475266) | pushed 4388be2..f67e975; service active; `/health` 200, UI 200 |
| Live chips | bin `bahco-4130` in the browser | group `Clearance presets`: Snug (0.5, title 'Snug: 0.5 mm, tight fit, for a tuned printer'), Standard `aria-pressed=true` (1 mm), Loose (2 mm), Roomy (3 mm) |
| Live notch chip | tool `bahco-4130` editor in the browser | button `Finger notch` with the 40 x 24 mm title beside `Cutout`; served chunks `0d6vr9u_vu8vb.js` (Clearance presets) and `2vf52t12n1yr1.js` (Finger notch) HTTP 200 |

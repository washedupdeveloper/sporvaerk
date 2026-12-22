# Tasks — m42-measure-shift-and-tool-ends

- [x] 1.1 `lib/toolOutline.ts`: `toolExtremes` (tip/back along the long axis), `constrainAngle` (Shift, 45°), `nearestExtreme`, `EXTREME_SNAP_RADIUS_PX`.
- [x] 1.2 `lib/toolOutline.test.ts` (+7) and `components/ReferenceScaleEditor.test.tsx` (+2, rim test re-pointed).
- [x] 2.1 `ImageHandleEditor.tsx`: precedence tip/back > Shift > rim > pointer; Shift mid-drag re-evaluate; tip/back markers; Shift + 45° in the hint.
- [x] 2.2 patch regenerated; `nix/tracefinity.nix` unchanged (same patch file, same two vitest files).
- [x] 2.3 docs `docs/usage-tracefinity.md`, `MILESTONES.md`.
- [x] 2.4 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 35 files / 272 passed (+7 `toolOutline.test.ts`, +2 `ReferenceScaleEditor.test.tsx`) |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; 10 openspec items incl. change/m42 and spec/tracefinity; e2e all scenarios passed |
| Live (phoenix) | `nix flake update sporvaerk` to c241d33, `sudo nixos-rebuild switch --flake .#workstation` | 8a1a679; nixos-system-workstation-26.11.20261020.5adc508 (2hc7yfwx...); service active; /health 200 |
| Live bundle | served /_next/static/chunks/2o11qcm54rbxm.js, 1kbzhwk76knvj.js, 1_p1en9jbpz4s.js (200 each, 28,894 / 18,605 / 22,926 B) | each carries `tool-tip`; sha256 9625bc5e77a9a20e / 7c6253e9c53089a6 / ee1aa154f87594a5 identical to the store build |

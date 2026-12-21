# Tasks — m39-label-rotation-and-channel-limits

- [x] 1.1 `lib/rotation.ts`: `dragTargetDegrees`, `dragRotation`, `rotationReadoutAnchor`.
- [x] 1.2 Tool, cutout and label rotate branches use the shared rule; badge anchored in mm.
- [x] 1.3 `lib/labels.ts` `labelHitBox` shared by the canvas; `RotationControl` shared by the toolbar.
- [x] 2.1 `lib/padding.ts` `clampDeltaToWall`; cutout drag always wall-clamped; resize never grows a sticking-out cutout.
- [x] 2.2 `lib/cutouts.ts` `layoutExtentMm`; auto-size includes channels.
- [x] 2.3 backend `_clip_cutter_to_interior`; channel cutter and chamfer clipped; channels cut with or without tools.
- [x] 2.4 tests and patch registration; docs.
- [x] 2.5 Gate green, archived.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 32 files / 245 passed (+2 rotation drag rule, +3 label box, +2 clampDeltaToWall, +1 layout extent, +1 label toolbar control, +3 label rotate in BinEditor: -86 deg locks to 270 deg, Shift 274 deg, -30 deg wraps to 330 deg; +2 channels: stuck-out channel dragged back to 89.4, top wall stops at y 19.6) |
| Backend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-cutouts -L` | 47 passed (+2: crossing channel cutter clipped to -60.15 with the inboard end at -31; generated 2 x 2 bin removal == clipped area x 12 mm within 2 pct and > 1000 mm3 below the unclipped stadium); pocket/chamfer/channel tests unchanged |
| Type check | `nix build .#tracefinity --no-link` | rc 0 |
| Gate | `nix flake check --keep-going` | `all checks passed!` (incl. e2e-tracefinity); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> 23f5eaf, `sudo nixos-rebuild switch --flake .#workstation` | nixos-system-workstation-26.11.20261020.5adc508 (rjlrnx8zjf5r0g5p5q8pabfnlr15yk9l); service active; `/health` 200 |
| Live bundle | chunk `/_next/static/chunks/1decknf3dq8xu.js` (HTTP 200, 71,677 B, sha256 6d56316973446054) byte-identical to the store, carries `label-rotation` (toolbar control) | backend src `_clip_cutter_to_interior` x3 |
| Live channel probe (temp 5 x 2 bin, tool shifted right, 60 x 26 channel at x = 2 spanning -28..32 mm; bin deleted) | generate without / with the channel, STL volumes | removed 8500.1 mm3 vs clipped expected 8578.1 (0.9 pct), unclipped stadium would remove 16906.6 -> wall saved 8406.5 mm3; watertight both; RESULT PASS; bins nest-probe, bahco-4130 and tools bahco-2101g, bahco-4130 untouched |

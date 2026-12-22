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

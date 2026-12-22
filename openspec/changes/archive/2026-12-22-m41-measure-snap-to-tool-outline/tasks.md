# Tasks — m41-measure-snap-to-tool-outline

- [x] 1.1 `frontend/src/lib/toolOutline.ts`: background fill, foreground rim, `nearestOutlinePoint`, `outlinePath`, `loadToolOutline`.
- [x] 1.2 `frontend/src/lib/toolOutline.test.ts`: 8 scenarios (rim on the tool, gradient backdrop, tool at the frame edge, two pieces + speck, flat colour, mostly foreground, too-small buffer, constants).
- [x] 2.1 `ImageHandleEditor.tsx`: `snapToToolOutline` prop — draws the outline and snaps the dragged handle within 14 screen px (`displayScale * zoom`).
- [x] 2.2 `ReferenceScaleEditor.tsx`: opts in; `components/ReferenceScaleEditor.test.tsx`: a drop 4 px off the rim lands on it, a drop 40 px away keeps the pointer.
- [x] 3.1 patch `patches/tracefinity-measure-snap-outline.patch` + `nix/tracefinity.nix` registration and the two vitest files in the frontend check.
- [x] 3.2 docs `docs/usage-tracefinity.md`, `AGENTS.md` Core modules row, `MILESTONES.md` M41 entry.
- [x] 3.3 Gate green, archived, deployed to phoenix.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 35 files / 262 passed (+8 `lib/toolOutline.test.ts`, +2 `components/ReferenceScaleEditor.test.tsx`) |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; 22 checks; openspec-validate 10 passed incl. change/m41; tracefinity-surface PASS (bundle carries tool-outline) |
| Type check | `nix build .#tracefinity --no-link` | rc 0 |
| Live (phoenix) | `nix flake update sporvaerk` to dcc4430, `sudo nixos-rebuild switch --flake .#workstation` | 0e2675c; nixos-system-workstation-26.11.20261020.5adc508 (5giw049r...); service active; /health 200 |
| Live bundle | served /_next/static/chunks/36x3u7z6cip0c.js, 26daznaijv_ek.js, 2jz_5x6d_d3ra.js (HTTP 200 each, 26,427 / 16,138 / 20,459 B) | each carries `tool-outline`; sha256 2e8559a2e9538f34 identical to the store chunk |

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

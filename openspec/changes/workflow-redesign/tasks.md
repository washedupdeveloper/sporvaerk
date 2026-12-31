# Tasks — workflow-redesign

- [x] 1. Palette, light theme, phone bottom bar.
- [x] 2. Tool library.
- [x] 3. Photo to outline.
- [x] 4. Bin editor.
- [x] 5. Tool settings, foam and tray.
- [x] 6. Server settings.
- [x] 7. Finger holes on the plane.
- [ ] 8. Gate (`cargo test --locked`, `pnpm test`, `pnpm check`, `nix flake check`), archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| backend tests | `cargo test --locked` | 269 passed |
| ui | `pnpm test`, `pnpm check`, `pnpm build` | 315 passed, 0 errors, built |
| running app | headless WebKit, test masker, 1440 and 447 px wide | upload to bin works in both themes |
| library | headless WebKit, 13 checks (order, selection, saved bins, undo, delete asks, phone width) | all pass |
| photo to outline | headless WebKit, 13 checks (asks before redraw, name and thickness saved, empty length) | all pass |
| bin editor | headless WebKit, 19 checks (live rebuild, grid, name, hole fields, undo, phone width) | all pass |
| foam, tray, stations | headless WebKit, 12 checks (stations saved, previews, stale files dropped, cells, phone width) | all pass |
| server settings, final run | headless WebKit, all stage checks again (56) and the ui-build string checks | all pass |
| finger holes | headless WebKit: drag, undo, redo, turned tool, plane matches the top view | pass |
| dark theme | headless WebKit, six screens scanned for large light surfaces | only the foam preview was, now inverted |
| gate | `nix flake check`, `openspec validate` | not run: no nix here |

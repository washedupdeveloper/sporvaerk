# Tasks — m8-outline2tray

- [x] 1.1 Spec delta: new capability `outline2tray` (outline → bin with pocket, sizing/height, pinned plugin).
  prove: `nix run .#openspec -- validate m8-outline2tray --strict`.
- [x] 1.2 `src/outline2tray/` (pure logic in `tray.py`, CLI in `__main__.py`) and `nix/outline2tray.nix` (`packages.gridfinity-plugin`, `packages/apps.outline2tray`, `checks.unit-outline2tray`, `checks.e2e-outline2tray`); `tests/test_outline2tray.py` (11), `tests/test_outline2tray_e2e.py` (6).
  prove: `nix build .#checks.x86_64-linux.unit-outline2tray -L`; `nix build .#checks.x86_64-linux.e2e-outline2tray -L`.
- [x] 1.3 Docs: `docs/usage-tray.md`; `DECISIONS.md` D18; `MILESTONES.md` M8; `ARCHITECTURE.md` (components, data contracts, flake outputs); `docs/workflow.md` produce table.
  prove: grep of the docs.
- [x] 1.4 Change archived, gate green.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Delta validates | `nix run .#openspec -- validate m8-outline2tray --strict` | `Change 'm8-outline2tray' is valid`; `validate --all --strict` 8 passed, 0 failed |
| Unit scenarios | `nix build .#checks.x86_64-linux.unit-outline2tray -L` | `11 passed` |
| E2E scenarios | `nix build .#checks.x86_64-linux.e2e-outline2tray -L` | `6 passed in 2.44s` (real `solidcraft-cli` + plugin zip, sandbox, offline) |
| Plugin zip pin | `nix store prefetch-file --json <release url>` | `sha256-20kqiYmoyNls+voKZr5HlTQeDgUw+qjZYKlui9wr88w=` |
| Plugin check | `solidcraft-cli plugin check --json <zip>` | `id gridfinity`, `version 1.7.6`, approval `5b443927c444e67e23e91bd9c7456c3a3593959dff610a8d1495a09788f25e87`; check output has no `archive` — the `plugin.install` dry run reports `archive db492a8989a8c8d96cfafa0a66be4795341e0e0530faa8d960a96e8bdc2bf3cc` |
| Plugin entries pass | `solidcraft-cli plugin test <zip> --json` | `bin`, `baseplate`, `drawer`, `panel`, `panel-*`, `quick-bin-*` passed (edit skipped: needs params) |
| Tray geometry | e2e `test_stl_is_watertight_and_centred_on_the_bin_outer_size` | STL watertight; bbox `83.5 × 125.5 × 25.1` mm = `42·2−0.5`, `42·3−0.5`, `3·7+4.1`, centred on the origin |
| Volume proof | e2e `test_pocket_cut_removes_area_times_depth_from_the_solid_bin` | `v_bin − v_design` = `Σ pocket area × 12 mm` within 0.05 mm³ |
| Unmirrored pocket | e2e `test_pocket_loop_is_not_mirrored` | imported body centroid matches the polygon centroid (writing +y mirrored it: 27 625.8 vs 49 069.5 mm³ removed) |
| Gate | `nix flake check --keep-going` | `all checks passed!` |

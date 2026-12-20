# Tasks — m7a-scan-handoff

- [x] 1.1 Spec delta: new capability `scan-handoff` (folder contract + scale, mesh-check, Windows batch).
  prove: `nix run .#openspec -- validate m7a-scan-handoff --strict`.
- [x] 1.2 `src/meshcheck` + `nix/meshcheck.nix` (`packages.mesh-check`, `apps.mesh-check`), `tests/test_meshcheck.py`; `checks.unit-meshcheck`.
  prove: `nix build .#checks.x86_64-linux.unit-meshcheck -L`.
- [x] 1.3 `scripts/realityscan-export.cmd` + `scripts/realityscan-export.obj.xml`; `checks.unit-realityscan-cmd`.
  prove: `nix build .#checks.x86_64-linux.unit-realityscan-cmd -L`.
- [x] 1.4 `docs/usage-realityscan.md`, `DECISIONS.md` D15, `MILESTONES.md` M7a status; the scan folder `~/tools-data/scans/bahco-4130` (five photos, `meta.json` typed distance 120 mm).
  prove: grep of the docs; `ls ~/tools-data/scans/bahco-4130/{photos,meta.json}`.
- [ ] 1.5 Acceptance (blocked on photos): one real scan exported and `mesh-check` prints its measurements.
  prove: `scripts\realityscan-export.cmd \\wsl.localhost\NixOS\home\nixolotl\tools-data\scans\<name>` then
  `nix run .#mesh-check -- ~/tools-data/scans/<name>`. Measured 2026-12-20: the five Bahco
  catalogue photos align to no component (`RealityScan.log`: features detected, reconstruction
  0.29 s, `calculateNormalModel` -> 0x5051 "You need to select a component"), so no mesh exists
  yet; 30–60 overlapping photos around the tool are needed. The change stays open until this
  row is ticked.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Delta validates | `nix run .#openspec -- validate m7a-scan-handoff --strict` | `Change 'm7a-scan-handoff' is valid`; `validate --all --strict` 7 passed |
| Mesh-check scenarios | `nix build .#checks.x86_64-linux.unit-meshcheck -L` | `11 passed in 4.43s` |
| Batch flags | `nix build .#checks.x86_64-linux.unit-realityscan-cmd -L` | passed: the script carries the headless pipeline and no `-silent`/`-stdConsole` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| RealityScan CLI | `RealityScan.exe -silent -stdConsole -newScene -quit` | exit `-2147024809` (0x80070057) with no command executed; without them the chain runs |
| Photos cannot align | `RealityScan.exe -headless -newScene -addFolder <photos> -align -quit` (five Bahco catalogue shots) | features 1462–7357 per image, `Reconstruction completed in 0.29 seconds`, no component; `calculateNormalModel` fails `0x5051` |
| Real scan | RealityScan headless on an overlapping photo set | **open** — needs ~30–60 photos around the tool with a scale reference |

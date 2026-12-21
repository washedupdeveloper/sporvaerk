# Tasks — m36-side-thickness

- [x] 1.1 `services/thickness.py`: `round_up_tenth`, `thickness_mm`, `profile_extremes`.
- [x] 1.2 schemas: `ThicknessMeasurement`, `ThicknessRequest`, `ThicknessExtremesResponse`, `Tool.thickness_mm` / `thickness_measurement`, `ToolSummary.thickness_mm`, `Session.kind`.
- [x] 1.3 routes: `POST /upload?kind=side`, `GET /sessions/{id}/thickness-extremes`, `POST /tools/{id}/thickness`, side sessions skipped by `GET /sessions`.
- [x] 1.4 frontend: `lib/thickness.ts`, `ThicknessDialog`, the tool page card, api + types.
- [x] 1.5 tests: `test_tracefinity_thickness.py`, `thickness.test.ts`, `ThicknessDialog.test.tsx`, e2e side profile.
- [x] 1.6 `patches/tracefinity-side-thickness.patch` registered in `nix/tracefinity.nix`.
- [x] 1.7 docs: usage doc section, DECISIONS row, MILESTONES M36, spec delta.
- [x] 1.8 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Backend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-cutouts -L` | 39 passed (27 + 12 in `test_tracefinity_thickness.py`: round up 9.25 -> 9.3, 76 px x 0.125 = 9.5, degenerate/absurd spans refused, extremes 95 px top y 0 base y 95, 18 deg tilt 95 px +- 1.5, session kind, tool keeps the measurement, request needs two points) |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 28 files / 220 passed (+4 `thickness.test.ts`, +2 `ThicknessDialog.test.tsx`: length prefilled 160 from the outline, setReference('side-1', {20,40}, {120,40}, 160) then traceTools; extremes 95 px at 0.1 -> readout 9.5 mm, Save -> setToolThickness('tool-1','side-1',{60,15},{60,110}) and onSaved/onClose) |
| E2E proof | `nix build .#checks.x86_64-linux.e2e-tracefinity -L` | `all scenarios passed`: side photo uploaded as a side session, scaled by the 60 mm pair, silhouette traced, `thickness-extremes` 9.5 mm at 0.1000 mm/px, stored on the tool with the side session, side session absent from `GET /api/sessions` |
| Gate | `nix flake check --keep-going` | `all checks passed!`; `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> 42e4c93, `sudo nixos-rebuild switch --flake .#workstation` | service active; `/health` 200 |
| Live probe (temp tool + sessions, all deleted) | side fixture 10 px/mm uploaded `kind=side` -> reference 600 px = 60 mm -> 0.10000 mm/px; isnet silhouette; `GET thickness-extremes` 9.5 mm, p1=(710,150) p2=(710,245) | stored on the temp tool: 9.5 mm with the side session, re-read from `GET /api/tools/{id}`; side session absent from `GET /api/sessions`; cleanup restored the 2 user tools |
| Live bundle | chunk `/_next/static/chunks/0pqhstj5syb9j.js` (HTTP 200, 58,684 B, sha256 06f212c0604ec740) byte-identical to the store | carries `Measure from side photo`; backend src has `thickness-extremes` |

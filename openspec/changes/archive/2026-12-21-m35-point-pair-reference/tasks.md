# Tasks — m35-point-pair-reference

- [x] 1.1 `image_processor.reference_scale_factor` + `MIN_REFERENCE_PX`.
- [x] 1.2 `schemas.py`: `ScaleReference`, `ReferenceRequest`, `ReferenceResponse`, `Session.scale_mode` / `scale_reference`.
- [x] 1.3 `POST /api/sessions/{id}/reference`; corners route sets `scale_mode = paper` and clears the reference.
- [x] 1.4 `lib/reference.ts` + `ReferenceScaleEditor.tsx`; corners step toggle, length field, px = mm readout; `afterScale()` shared.
- [x] 1.5 tests: `test_tracefinity_reference.py`, `reference.test.ts`, 3 page tests, e2e reference session.
- [x] 1.6 `patches/tracefinity-reference-scale.patch` registered in `nix/tracefinity.nix`.
- [x] 1.7 docs: usage doc section, DECISIONS row, MILESTONES M35, spec delta.
- [x] 1.8 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Backend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-cutouts -L` | 28 passed (21 + 7 in `test_tracefinity_reference.py`: scale 100 mm / 200 px = 0.5 mm/px; diagonal (3,4) = 5 px; 5 px minimum passes, 4.9 px refused; non-positive length refused; request bounds; session `scale_mode`/`scale_reference` round-trip) |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 26 files / 214 passed (+7 `reference.test.ts`, +3 trace page tests: the pair and length are posted as `setReference('session-1', {20,40}, {120,40}, 50)` and the tracer runs at that scale landing on Select Tools with `setCorners` never called; Continue disabled without a length; a 2 px pair is refused before posting) |
| E2E proof | `nix build .#checks.x86_64-linux.e2e-tracefinity -L` | `all scenarios passed`: reference session uploaded, pair 210 mm across the detected A4 edge -> `px_distance` and `scale_factor = 210 / px` within 1e-6, 2 px pair -> 400, reference-scaled trace of the fixture tool measures 95.5 x 137.6 mm (true 96 x 138) at 0.1789 mm/px |
| Gate | `nix flake check --keep-going` | `all checks passed!`; `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> 718b8cc, `sudo nixos-rebuild switch --flake .#workstation` | service active; `/health` 200 |
| Live probe (fixture, temp session deleted) | upload tests/make-fixture.py (1563 x 2048, 4 corners) -> `POST /reference` p1=(194,194) p2=(1368,194) 210 mm | `px_distance` 1174.0, `scale_factor` 0.17888 mm/px, `scale_mode` reference with the pair stored; 2 px pair -> 400; isnet trace -> 95.5 x 137.6 mm (truth 96 x 138) |
| Live bundle | chunk `/_next/static/chunks/1-t4f-ol63z0f.js` (HTTP 200, 44,213 B, sha256 4cff01888b2d8552) byte-identical to the store | carries `Measured length (mm)`; backend src has `reference_scale_factor` (2x) |

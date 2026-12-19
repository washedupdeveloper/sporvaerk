# Tasks — tracefinity-stadium-finger-slot

- [x] 1.1 Comparison of tooltrace.ai with Tracefinity 0.12.0 and upstream issue status; decision on what to develop (`docs/research/tooltrace-vs-tracefinity.md`).
  prove: `test -f docs/research/tooltrace-vs-tracefinity.md`.
- [x] 1.2 Spec delta validated.
  prove: `nix run .#openspec -- validate tracefinity-stadium-finger-slot --strict`.
- [x] 2.1 Backend patch: `FingerHole.shape` + `_stadium_profile_pts` + cutter + chamfer.
  prove: `nix build --no-link -L .#checks.x86_64-linux.unit-tracefinity-stadium`.
- [x] 2.2 Frontend patch: cutout mode, capsule rendering, corner resize and rotation, default 40x20 mm.
  prove: `nix build --no-link .#tracefinity-frontend` and `nix build --no-link .#checks.x86_64-linux.tracefinity-surface`.
- [x] 2.3 e2e scenario: stadium slot accepted by PUT, round-trips on the tool detail, bin watertight and lighter.
  prove: `nix build --no-link -L .#checks.x86_64-linux.e2e-tracefinity`.
- [x] 2.4 Gate green; change archived.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Patch applies to tag 0.12.0 and all unit tests pass in the sandbox | `nix build --no-link -L .#checks.x86_64-linux.unit-tracefinity-stadium` | patch applied to 7 files; `8 passed in 1.25s` |
| Patched frontend builds | `nix build --no-link .#tracefinity-frontend` | exit 0, Next standalone in the store |
| Built frontend ships the mode | `nix build --no-link .#checks.x86_64-linux.tracefinity-surface` | passes (greps `Stadium slot`) |
| API accepts a stadium slot and keeps width/height | e2e `PUT /api/tools/<id>` then `GET /api/tools/<id>` | PASS `tool accepts a stadium finger slot`, PASS `stadium slot round-trips with its dimensions` |
| Bin with a stadium slot is watertight and lighter | e2e generate baseline and slot bin | PASS, 488,262.3 mm³ → 478,639.1 mm³, watertight |
| All e2e scenarios including the old ones | `e2e-tracefinity` | `all scenarios passed` |

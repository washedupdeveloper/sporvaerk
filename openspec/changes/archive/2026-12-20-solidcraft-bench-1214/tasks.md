# Tasks — solidcraft-bench-1214

- [x] 1.1 Spec delta: both snapshots pass v1 at the 65 % key floor; the floor refusal is documented as a key property.
  prove: `nix run .#openspec -- validate solidcraft-bench-1214 --strict`.
- [x] 1.2 Run 1214 on the CAD key at 65 % and repeat 1017 at the same floor.
  prove: `run-1214-65.log` (`run 1: 11/11 passed`, 116.7 s), `run-1017-65.log` (`run 1: 11/11 passed`, 284 s).
- [x] 1.3 `docs/usage-solidcraft.md`, `DECISIONS.md` O8, `MILESTONES.md` M5 updated; change archived.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| 1214 passes v1 at the 65 % floor | `bench-assistant … --model deepseek-v4.1-flash-1214` | `run 1: 11/11 passed`; total 116.7 s, 2.1–22.3 s/task |
| 1017 passes v1 at the 65 % floor | same with `--model deepseek-v4.1-flash-1017` | `run 1: 11/11 passed`; total 284 s, 9–48 s/task |
| 1214 at one-token probe on the CAD key | direct `/v1/chat/completions` probe | `attempt 0 -> 200 OK` (was 503 at the 70 % floor) |

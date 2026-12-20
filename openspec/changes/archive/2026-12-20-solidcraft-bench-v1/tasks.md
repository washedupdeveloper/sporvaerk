# Tasks — solidcraft-bench-v1

- [x] 1.1 Spec delta for the keyed-endpoint benchmark path and the measured run.
  prove: `nix run .#openspec -- validate solidcraft-bench-v1 --strict`.
- [x] 1.2 `scripts/auth-proxy.py` added to the repo (stdlib loopback proxy: bearer injection, SSE streaming, dotenv/env key, 127.0.0.1 only, no secret in logs).
  prove: `nix build --no-link -L .#checks.x86_64-linux.unit-auth-proxy`.
- [x] 1.3 `tests/test_auth_proxy.py` (stub upstream: header replaced, path/body forwarded, SSE, GET, dotenv, no-key refusal) + `checks.unit-auth-proxy`.
  prove: `nix develop -c pytest -q tests/test_auth_proxy.py`.
- [x] 1.4 Benchmark run: app `--control 9271`, WSL CLI 0.68.0, proxy 8787; v1 11 tasks on `deepseek-v4.1-flash-1017` → 11/11; `deepseek-v4.1-flash-1214` refused by the key's 70 % discount floor.
  prove: bench logs `run-1017.log` (`run 1: 11/11 passed`), `results-full-1017.json`; `run-1214.log` (`0/11`, items `HTTP 503 minimum_discount_supply_cooldown`).
- [x] 1.5 `docs/usage-solidcraft.md` benchmark section + table; `DECISIONS.md` O8; `MILESTONES.md` M5 status; change archived.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| 1017 passes the v1 test on 0.68.0 | `bench-assistant --connect 127.0.0.1:9271 --base-url http://127.0.0.1:8787/v1 --model deepseek-v4.1-flash-1017 --timeout-s 600` | `run 1: 11/11 passed`; task seconds 27.8, 24.8, 22.0, 40.0, 39.2, 43.5, 34.6, 9.3, 13.5, 18.7, 30.8 (total 304.2 s) |
| 1214 refused by the CAD key's discount floor | same with `--model deepseek-v4.1-flash-1214` | `run 1: 0/11 passed`, every task `gave up after errors` in 1–2 s; item notice `HTTP 503 (N seller(s) meeting your minimum 70% estimated discount for 'deepseek-v4.1-flash-1214' are temporarily unavailable … the floor was not lowered)` |
| The refusal is the key, not the endpoint or the model | direct one-token request per key/model | CAD key: 1017 200, 1214 503 once and 200 once (quiet moment); Hermes key: both 200 |
| Proxy injects the bearer key and streams SSE | `nix build --no-link -L .#checks.x86_64-linux.unit-auth-proxy` | `3 passed` (header replaced, path/body forwarded, SSE intact, GET, dotenv, no key in log, refuses without key) |
| Devshell runs the proxy tests | `nix develop -c pytest -q tests/test_auth_proxy.py` | `3 passed` |

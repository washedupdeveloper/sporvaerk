# Design — solidcraft-bench-v1

## Decisions

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| D1 | Ship the loopback auth proxy (`scripts/auth-proxy.py`) as the repo's documented path for keyed endpoints in `bench-assistant`, rather than patching the app or scripting a keychain entry. | Upstream patch/wait (blocked on upstream); reading the Windows Credential Manager entry (secret extraction, refused); using the Hermes key for the runs (mixes cost tracking, which the owner wanted separate). | `checks.unit-auth-proxy`: stub upstream sees `Authorization: Bearer <key>` (client-sent wrong key replaced), path `/v1/chat/completions` not doubled, body byte-identical, SSE chunks intact, `GET /v1/models` forwarded, dotenv key loaded, no key string in stderr, exit non-zero without a key. |
| D2 | Run the benchmark from the WSL 0.68.0 CLI against the Windows 0.68.0 app on `--control 9271`, with the proxy on WSL `127.0.0.1:8787` (the Windows app reaches it via `networkingMode=mirrored`). | Windows `solidcraft-cli.exe` (same OS, but the repo's pinned CLI is the WSL one); WSLg GUI app (no window/GPU path needed; keychain under WSL absent). | WSL→Windows loopback reachable (bench turns ran), Windows→WSL reachable (throwaway `http.server` answered `http=200`). |
| D3 | Record 1017's measured row and 1214's *refusal* honestly instead of presenting 1214 as a model result. | Using the Hermes key to force a 1214 number (contradicts the CAD-only tracking requirement); retrying the 1214 run until a window opens (flaky: the one probe that returned 200 was a quiet moment; the full run hit 503 on 11/11 tasks). | 1017: `run 1: 11/11 passed`, task seconds 27.8/24.8/22.0/40.0/39.2/43.5/34.6/9.3/13.5/18.7/30.8 = 304.2 s. 1214: items carry `HTTP 503 … meeting your minimum 70% estimated discount … temporarily unavailable … the floor was not lowered`; direct probe on the CAD key 200 once then 503; Hermes key 200 on both models. Surplus market page: 1214 top offer 92 % off, median live 44 %, 7-day realised 65.3 %. |
| D4 | Benchmark procedure and results live in `docs/usage-solidcraft.md`; O8 and M5 status updated. | A separate results directory with raw JSON (182 KB of conversations; kept in the session scratch instead). | Table in docs matches the bench markdown (`Result: 11/11`, SolidCraft 0.68.0). |

## Traps

- `bench-assistant` needs a **running app** (control channel); it is not a CLI-only mode.
- `add_agent` through the control channel always sets `key=false`; keys only exist for UI-added
  agents, looked up in the keychain by agent id, so the `bench` agent never sends a header.
- Surplus refusals are distinguishable: 402/401 = no header/key, 503
  `minimum_discount_supply_cooldown` = the key's discount floor, 403 `model_not_in_key_scope` =
  key scope. The 503 is deterministic while the floor excludes the model; retrying the same
  model cannot change it.

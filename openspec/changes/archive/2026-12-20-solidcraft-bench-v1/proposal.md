# bench-assistant measured on 0.68.0, with the keyed-endpoint proxy

## Why

M5's last open item asked for a measured model comparison from `bench-assistant` on the
pinned release. Running it exposed a defect in SolidCraft 0.68.0 and a keying problem:
`bench-assistant` talks to a **running desktop app** over its control channel and creates its
API agent keyless (`ui.agent_chat add_agent` forces `key = false`; the app reads keys only
for UI-added keychain entries, by agent id), so a hosted endpoint answers 402/401. The
Surplus CAD key also carries a 70 % minimum-discount floor, which refuses
`deepseek-v4.1-flash-1214` most of the time.

## What Changes

- `scripts/auth-proxy.py`: stdlib loopback OpenAI-compatible proxy that forwards to the
  upstream, replaces `Authorization: Bearer <key>` (key from an env var or a dotenv file),
  streams SSE responses, binds 127.0.0.1 only, logs method/path/status and never the key.
- `tests/test_auth_proxy.py` + `checks.unit-auth-proxy`: stub upstream on loopback proves
  header replacement, path/body forwarding (no doubled `/v1`), SSE streaming, GET
  pass-through, dotenv key loading, no key in the log, and a refusal to start without a key.
- `docs/usage-solidcraft.md`: the benchmark procedure (app `--control <PORT>`, proxy, CLI
  invocation) and the measured table; `DECISIONS.md` O8 and `MILESTONES.md` M5 updated.

## Measured (SolidCraft 0.68.0, v1, one run each, CAD-only key, 2026-12-20)

| model | pass | total task time | note |
| --- | --- | --- | --- |
| `deepseek-v4.1-flash-1017` | 11/11 | 304 s (9–44 s/task) | via the loopback proxy |
| `deepseek-v4.1-flash-1214` | 0/11 | 15 s | `HTTP 503 minimum_discount_supply_cooldown` on every task (key's 70 % floor), not a model result |

## Out of scope

- The local GGUF row (M6: the 9070 XT endpoint).
- Fixing the keyless-agent defect upstream (reported in docs; a workaround is shipped).

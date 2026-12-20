# bench-assistant: 1214 measured at the CAD key's 65 % floor

## Why

The previous change recorded `deepseek-v4.1-flash-1214` as unmeasurable on the CAD-only key:
every task failed with `HTTP 503 minimum_discount_supply_cooldown` at the key's 70 %
minimum-discount floor. The owner lowered the key's limit to 65 %, which made 1214 reachable;
the comparison needs the 1214 row and a same-floor repeat of 1017.

## What Changes

- `docs/usage-solidcraft.md` benchmark table: both snapshots at the 65 % floor — 1017 11/11
  in 284 s, 1214 11/11 in 117 s (2.4× faster); the 70 %-floor refusal is kept as the
  explanation of the earlier 0/11 row.
- `DECISIONS.md` O8 and `MILESTONES.md` M5 updated: both measured on v1; the assistant stays
  on 1017 for its #4851 v2 record (12/12) until 1214 has a v2 score.
- No code change: the proxy, app/CLI and harness are the same as `099b462`.

## Measured (SolidCraft 0.68.0, v1, one run each, CAD-only key, 65 % floor, 2026-12-20)

| model | pass | total task time | per task |
| --- | --- | --- | --- |
| `deepseek-v4.1-flash-1017` | 11/11 | 284 s | 9–48 s |
| `deepseek-v4.1-flash-1214` | 11/11 | 117 s | 2–22 s |

## Out of scope

- A v2 test for 1214 (the shipped `bench-assistant` only runs v1's eleven tasks).
- The local GGUF row (M6).

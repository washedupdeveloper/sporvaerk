# Design — solidcraft-bench-1214

## Decisions

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| D1 | Re-run 1017 at the 65 % floor so both rows share the key's current condition. | Citing the earlier 304 s (70 % floor) for 1017 next to a 65 %-floor 1214 run (different purchase conditions, different time of day). | 1017 at 65 %: `run 1: 11/11 passed`, 284 s (9–48 s/task) — same outcome as the 70 %-floor run (304 s), so the floor change did not alter the scores, only eligibility. |
| D2 | Keep the assistant on 1017 despite 1214 winning on speed at equal v1 scores. | Switching the assistant to 1214 on v1 alone (v1 is an 11-task script; the distinguishing evidence in #4851 is v2, where 1017 scored 12/12 and 1214 has no recorded score here). | Table + O8 say both are 11/11 v1, 1214 117 s vs 1017 284 s; switch if 1214 gets a v2 score. |
| D3 | No code change; docs and decision rows only. | Adding a repeat harness flag / tweaking the proxy (nothing failed). | `git diff` of this change touches docs + openspec + DECISIONS/MILESTONES only. |

## Measurements

- 1214, 65 % floor: 11/11; task seconds 13.1, 8.8, 5.8, 6.4, 9.9, 19.1, 14.4, 5.3, 2.1, 22.3, 9.3 = 116.7 s.
- 1017, 65 % floor: 11/11; task seconds 22, 11, 21, 33, 36, 48, 23, 17, 9, 41, 23 = 284 s.
- 1017, 70 % floor (earlier): 11/11 in 304.2 s. 1214, 70 % floor (earlier): 0/11 in 15 s,
  every item `HTTP 503 minimum_discount_supply_cooldown`.
- The control port stayed `9271`; app and CLI both 0.68.0; proxy 127.0.0.1:8787 with
  `SURPLUS_CAD_API_KEY`.

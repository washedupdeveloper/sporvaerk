## ADDED Requirements

### Requirement: Both flash snapshots pass the v1 assistant test at the CAD key's floor

With the CAD key's minimum-discount floor at 65 % and the SolidCraft 0.68.0 app running a
control channel, the documented proxy run of `bench-assistant` MUST pass the eleven v1 tasks
for both `deepseek-v4.1-flash-1017` and `deepseek-v4.1-flash-1214`, and the documentation MUST
record both rows at that floor together with the earlier 70 %-floor refusal as a property of
the key.

#### Scenario: 1214 scores 11/11 at the 65 % floor

- **WHEN** `bench-assistant` runs the v1 test for `deepseek-v4.1-flash-1214` through the
  proxy on the CAD key at 65 %
- **THEN** the summary is `11/11 passed` and the task times total about 117 s

#### Scenario: 1017 scores 11/11 at the same floor

- **WHEN** the same run is repeated for `deepseek-v4.1-flash-1017`
- **THEN** the summary is `11/11 passed` and the task times total about 284 s

#### Scenario: The floor change altered eligibility, not scores

- **WHEN** the docs are compared across the floor change
- **THEN** 1017 shows 11/11 at both 70 % (304 s) and 65 % (284 s), and 1214 shows 0/11 at
  70 % (`HTTP 503 minimum_discount_supply_cooldown`) and 11/11 at 65 %

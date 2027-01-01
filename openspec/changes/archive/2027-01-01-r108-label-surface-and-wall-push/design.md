# Design — r108-label-surface-and-wall-push

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | Surface inside the interior = `wall_top_z`; the lip top only on the rim band | the tray floor inside the interior (r105: engraved into air) | probe: lipped bin, label at (42,21), raised +1.2128 = area x depth; rim (2,1.05) raised +1.2680 on the lip top |
| 2 | `nudge` falls back to the four axis moves when `separate` would leave the bounds | answering 409 whenever the line of centres crosses the wall | margin test: a label against the wall moves in y only and stays inside its bounds |
| 3 | `label_shifts` returns None only when `nudge` finds no legal move | always returning some shift | margin test: a ring filling the keep-out answers None |
| 4 | `nudge` lives beside `label_shifts`, `separate`/`axis_push`/`overlaps` untouched | editing `separate` | the 12 pre-existing margin tests unchanged |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | probe on a lipped bin | interior label engraved delta 0.0 at the floor rule; wall-pinned label 409 |
| After | `cargo test -p sporvaerk-geom` | 70 passed |

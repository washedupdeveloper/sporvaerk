# Design — r107-label-tool-margin

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | `label_shifts` reuses `separate`, `axis_push` and `margin_footprint` from `margin.rs`; `tool_margin_shifts` is untouched | a second separation loop; changing `tool_margin_shifts` | existing tool-margin tests unchanged and green |
| 2 | Pockets are anchors, labels give way | half each | api: a label on a tool's pocket moves; the tool's placement is unchanged |
| 3 | The label's allowed box is the keep-out rect itself (margin .. outer − margin) | adding half-extents twice (pushed the wall-clamped label 13 mm in) | api: wall-clamped label stays at 11 + hw |
| 4 | Unsettleable -> 409 with the tool-margin wording | silently clamping | api: 30 mm label on a 2 x 1 bin -> 409 |
| 5 | UI drag guard reuses `pointInRing` against `it.margin` | a new rectangle overlap | plane: the preview refuses inside a band |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| geom | `cargo test -p sporvaerk-geom margin` | 12 passed incl. the two new label tests |
| api | `cargo test -p sporvaerk-api a_label_` | 3 passed (wall keep-out, tool margin, 409) |

# Design — r106-label-keepout

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | `label_extents` from the rotated rings' bounding box | size × text length | geom: extents turn with a 90 degree rotation (hw/hh swap) |
| 2 | Reuse `channel_centre_bounds` + `clamp_channel_centre` with the existing `margin` | a label-specific bound | api: x 2 becomes 11 + hw, y 1 becomes 11 + hh |
| 3 | The rings answer returns the clamped labels; the UI adopts them | clamping in TypeScript | `RingsResult.labels`, adopted on a matching length like channels |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| geom | `cargo test -p sporvaerk-geom text` | 4 passed incl. extents + rotation |
| api | `cargo test -p sporvaerk-api a_label_` | 2 passed incl. keep-out clamp |

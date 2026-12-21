# Design — m32-finger-channels

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | A channel is a **bin-level `FingerHole` list** on `BinModel` (`channels`), reused by `GenerateRequest`; frontend holder id `CHANNELS_ID = '__channels__'` lets the M29–M31 cutout machinery treat it as the holes of a pseudo-tool, so drag, resize, rotate, delete, depth override and the M30 limits work unchanged. | A new Channel model with its own fields (same geometry as a cutout; duplicated validation); forcing channels into `placed_tools` (no outline to cut). | `BinEditor.channels.test.tsx` 3 tests; `test_tracefinity_channels.py` 5 tests. |
| D2 | **Cut**: `_make_finger_channels` wraps the channels in a synthetic `ScaledPolygon("channels", [], …)` and calls `_make_finger_holes`, so every cutout shape and per-hole `depth_override` apply as-is; depth defaults to `bin_config.cutout_depth`; y is flipped like a placed tool (`-(y_mm + offset_y)`); x/y are bin-space (offset by the bin centre). | A separate stadium-only cutter (no rounded square / circle channels, no depth override); treating a channel as a zero-width polygon pocket. | `test_channel_cuts_at_the_cutout_depth` (z 18..30.01 for depth 12, wall top 30); `test_channel_has_the_stadium_extents_and_sits_in_bin_space` (60 x 26 at (-21, 21)); `test_channel_depth_override` (6 mm). |
| D3 | A channel is **not** clamped against any tool (there is no owning tool), so `others` for its limit checks is **all** placed tools' outlines: the 5 mm padding gap and 6.6 mm wall margin of M30 apply to a channel against every tool. | Excluding the tools it overlaps (the whole point is that it spans them — but the model cannot know which pockets it "serves", and cutting across a pocket is fine, the padding is to the pocket walls). | `drags it alone, clamped by the bin limits` (stops at x = 89.4 = 126 - 6.6 - 30); `test_channel…` bin-space check. |
| D4 | The Channel button places a **60 x 26 mm stadium at the bin centre** (`CHANNEL_LENGTH_MM = 60`, thickness = the 26 mm pinch-notch thickness), snapped to the grid, and selects it; the user drags/resizes it over the pockets. | A prompt for length (modal for a default); a 44 mm pinch-notch default (shorter than most multi-tool rows). | `adds a 60 x 26 channel at the bin centre` — (63, 42) in a 126 x 84 bin. |
| D5 | Channels live in the bin's **undo/redo history** and its save payload; nest / optimise refresh them from the server response (`channels ?? []`). | Keeping them out of history (undo would silently leave channels behind). | page `BinHistoryState` includes `channels`; `handleChannelsChange` commits. |

## Notes

- The bin page filters nothing: `channels` is sent to `updateBin` and read back from
  `getBin` (`?? []`).
- Foam exports and channel chamfers are deferred (see proposal).

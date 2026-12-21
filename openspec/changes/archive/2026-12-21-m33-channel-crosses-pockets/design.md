# Design — m33-channel-crosses-pockets

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | For a channel, the "other outlines" list used by the cutout clamp is **empty** (`othersFor(CHANNELS_ID) === []`): the bin wall margin still holds it, the 5 mm padding gap to tools does not. A tool's own cutout keeps both. | Keeping the tool gap (M32 — the channel could not reach the pockets it is for); exempting only the tools it overlaps (the model cannot tell which pockets a channel "serves"; crossing any pocket at the same depth is harmless). | `BinEditor.channels.test.tsx` `may cross the pockets it joins` (x = 36.6 < 50, inside the outline); existing `drags it alone, clamped by the bin limits` still stops at 89.4. |
| D2 | The join needs **no extra geometry**: the channel cutter (`_make_finger_channels` → `_make_finger_holes`) and the pocket cutter (`_make_polygon_cutouts`) both extrude `pocket_depth + 0.01` from `wall_top_z - pocket_depth` with the same `cutout_depth`, so wherever they overlap the union is one opening of one depth. | A dedicated "join" pass (unioning the pocket and channel polygons before extruding); cutting the channel deeper (it would floor through the pocket floor). | `test_channel_and_pocket_cut_from_the_same_top_to_the_same_floor`: z min/max equal within 1e-6 and plan overlap > 1 mm. |
| D3 | The same rule (wall only) covers **resize and rotate** as well as the drag, since all three branches share `othersFor(dragging.toolId)`. | Applying it to the drag only (a resize could not grow the channel across a pocket). | the three branches call `othersFor`; `BinEditor.cutoutHandles.test.tsx` tool-cutout limits (padding gap 95) still pass. |

## Notes

- The per-tool cutout limits (M30) are unchanged: only the pseudo-holder `CHANNELS_ID` skips
  the tool gap.
- Foam/DXF exports and channel chamfers remain deferred from M32.

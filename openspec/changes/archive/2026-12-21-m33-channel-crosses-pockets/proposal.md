# A channel crosses the pockets it joins

## Why

The owner's wrenches reference (the red slot between the two rows of wrench pockets) shows the
shared channel as one long slot that **overlaps the pocket ends** and joins the pockets into
one opening: the finger goes into the channel and reaches any wrench. M30's cutout clamp and
M32's channel reused it, so a channel had to stay 5 mm clear of every tool outline: it could
not reach the pockets at all — with a 10 mm rib between two rows, a 26 mm channel could not
be placed between them either.

## What Changes

- `frontend/src/components/BinEditor.tsx`: `othersFor(toolId)` — for a channel
  (`CHANNELS_ID`) the list of other outlines is empty, so the drag, resize and rotate clamps
  apply the bin's wall margin (inset + clearance + padding) and nothing else; a tool's cutout
  keeps the padding gap to the other tools exactly as before.
- tests: `BinEditor.channels.test.tsx` gains `may cross the pockets it joins — only the wall
  holds it` (dragged left across the tool outline it lands at x = 36.6, inside it);
  `tests/test_tracefinity_channels.py` gains
  `test_channel_and_pocket_cut_from_the_same_top_to_the_same_floor` (pocket and channel
  cutters both span z 18..30.01 and overlap in plan, so the union cuts one slot).
- `patches/tracefinity-finger-channels.patch` regenerated; docs, DECISIONS row, MILESTONES
  M33, spec delta (MODIFIED the M32 requirement).

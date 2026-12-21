# Text labels rotate like everything else; finger channels stay inside the bin

## Why

Two gaps left by the recent milestones. Text labels have a corner rotate handle, but it turns
freely: no quarter-turn magnet, no Shift override, no degree readout, no toolbar control — the
tools and cutouts have all three since M20/M26. And a finger channel is held by the wall only
while its drag starts inside the limits: a channel that already sticks out (the grid shrank
after Nest/Optimise, the padding changed) drags through the wall, the auto-size grid ignores
channels, and the generator never clipped a channel cutter to the bin interior the way the
pocket cutters are clipped.

## What Changes

- shared rotation: `lib/rotation.ts` gains `dragTargetDegrees`, `dragRotation` and
  `rotationReadoutAnchor`; the tool, cutout and text-label rotate branches all call them; the
  readout badge is anchored by mm coordinates (`{ x, y, angle }`) so any of the three can show
  it; `lib/labels.ts` (`labelHitBox`) is the one text-label box, used by the canvas hit rect,
  the selection frame and the badge; `BinEditorToolbar` has one `RotationControl` (readout +
  90 degree steps) for the selected tool and the selected label.
- channel limits: `lib/padding.ts` gains `clampDeltaToWall` (the wall keep-out for a body that
  may already be outside it) used by the cutout drag; a cutout that sticks out does not grow
  when resized; `lib/cutouts.ts` gains `layoutExtentMm` (tools + channel footprints) so
  auto-size grows the grid around a channel too.
- backend: `_clip_cutter_to_interior` clips a cross-section cutter batch to the interior prism;
  the channel cutter and the channel chamfer are clipped; channels (and their chamfer) are cut
  whether or not the bin holds any tools.
- tests: `lib/labels.test.ts`, `components/BinEditor.rotation.test.tsx` (new); additions to
  `lib/rotation.test.ts`, `lib/padding.test.ts`, `lib/cutouts.test.ts`,
  `components/BinEditorToolbar.rotation.test.tsx`, `components/BinEditor.channels.test.tsx`;
  `tests/test_tracefinity_channels.py` (+ clipped cutter extents, + generated bin removal
  equals the clipped area x depth).

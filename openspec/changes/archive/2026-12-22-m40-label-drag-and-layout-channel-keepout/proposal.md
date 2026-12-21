# A label drags freely after a layout; Nest and Optimise keep finger channels inside the wall keep-out

## Why

Two regressions reported from the bin editor. Pressing **Optimise layout** can move a tool
underneath a text label; the label's drag then refuses every position outside the tool
outline it now sits in (the drag handler kept a "same zone" guard: the label had to stay
inside, or outside, every cutout it started in), so the label sticks at the outline edge and
cannot be dragged where the user wants it. And when **Optimise layout** or **Nest tools**
packs the tools into a smaller grid, the bin's finger channels are left at their old bin
millimetres: they end up in the wall margin or past the wall instead of keeping the
clearance and padding from the sides.

## What Changes

- `BinEditor.tsx`: the text-label drag drops the same-zone guard (and the helpers only it
  used); a label follows the pointer across tool outlines. The generator already resolves
  its height from where its anchor lands (cutout floor inside a pocket, bin surface
  otherwise), so the drop is unambiguous.
- backend `services/nesting.py`: `channel_half_extents` (the rotated footprint of a channel,
  mirroring the editor's `cutoutFootprint`) and `clamp_channels_to_wall` -- each channel's
  centre is clamped so its footprint keeps `inset + clearance + padding` from every wall, the
  same rule the editor's drag applies (`clampDeltaToWall`); a channel larger than the
  keep-out is centred.
- backend `api/routes.py`: `_layout_bin` (the shared body of nest and optimise) clamps the
  bin's channels into the wall keep-out of the grid it chose, after `_apply_layout`.
- tests: `components/BinEditor.labels.test.tsx` (new, 2 scenarios);
  `tests/test_tracefinity_nesting.py` (+5: pulled inside, left alone, centred when wider,
  rotated footprint, nest result); `tests/e2e-tracefinity.py` (nest and optimise keep a
  channel inside the wall keep-out).
- patch `patches/tracefinity-label-drag-channel-keepout.patch`, registered in
  `nix/tracefinity.nix` beside the new vitest file.

## Out of scope

- The label is not clamped to the bin bounds (a label could already be dragged past the rim).
- Channels are not part of the packer's search: a layout does not reserve space for a
  channel, it only pulls the channel inside the grid the packer chose.
- A label left over a tool after a layout is not moved by the layout.

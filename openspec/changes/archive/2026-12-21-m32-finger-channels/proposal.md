# Finger channels: bin-level slots across several tools

## Why

The owner asked for "a single finger 'channel' that goes through multiple tools", and after
M29/M30/M31 each cutout is its own body in the bin editor. A cutout lives on its tool, so a
slot that serves a row of tools (e.g. wrenches in a row) still belongs to just one of them
and cannot outlive it. A channel is the bin-level object: one pill slot, stored on the bin,
cut through the pocket depth, spanning as many pockets as it is dragged over.

## What Changes

- backend
  - `app/models/schemas.py`: `BinModel.channels`, `GenerateRequest.channels`,
    `BinUpdateRequest.channels` (`list[FingerHole]`, bin-space mm).
  - `app/api/routes.py`: bin update stores `channels`; `_generate_bin_stl` hashes them into
    the cache key and passes them to `GenerateRequest`.
  - `app/services/stl_generator_manifold.py`: `_make_finger_channels(config, wall_top_z,
    max_depth, offset_x, offset_y)` — a synthetic carrier polygon with no outline whose
    finger holes are the channels, cut by `_make_finger_holes` (stadium / rounded square /
    fillet / rectangle / circle / cylinder, per-hole `depth_override`, global cutout depth);
    called in `generate_bin` inside the polygon block.
  - `tests/test_tracefinity_channels.py` (5 tests) added to `unit-tracefinity-cutouts`.
- frontend
  - `lib/cutouts.ts`: `CHANNELS_ID = '__channels__'` (the holder id that lets channels ride
    the cutout machinery), `CHANNEL_LENGTH_MM = 60`, `CHANNEL_THICKNESS_MM` (= 26).
  - `types/index.ts`, `lib/api.ts`: `BinData.channels`, `updateBin({ channels })`.
  - `components/BinEditor.tsx`: `channels` / `onChannelsChange` props; `holesFor` /
    `setHolesFor` route the hole drag, resize, rotate, delete and depth override to the
    channels when the holder id is `CHANNELS_ID` (the limits always compare against the
    tools' outlines, so a channel keeps 5 mm off every tool); `handleAddChannel` (60 x 26
    stadium at the bin centre, snapped, selected); toolbar `onAddChannel`.
  - `components/BinEditorToolbar.tsx`: the **Channel** button (Minus icon) beside Text.
  - `components/BinEditorCanvas.tsx`: channels drawn by `CutoutOverlay` in bin space; the
    selected channel shows the same corner/rotate handles as a cutout.
  - `app/bins/[id]/page.tsx`: `channels` state, loaded from the bin, saved with the bin,
    tracked by undo/redo (BinHistoryState) and refreshed by nest / optimise.
  - `components/BinEditor.channels.test.tsx` (3 tests).
- `patches/tracefinity-finger-channels.patch`; docs, DECISIONS row, MILESTONES M32, spec.

## Left for later

- Foam cut sheets (`tray2foam` / DXF) still follow tool outlines only; a channel is not in
  the 2D exports yet.
- Chamfering a channel (`cutout_chamfer` > 0 cuts chamfers for holes, not for channels).
- The wrenches photo is still needed for the auto-placement idea (one channel found across a
  row of tools at a shared offset); this ships the manual channel that idea builds on.

# Proposal — m45-channel-regenerate

## Why

A finger channel is cut into the bin, but editing one left the 3D preview and the export
stale. The channel is saved (`updateBin` sends `channels`) and it already counts towards the
auto-size grid, so the layout followed; the STL did not. In `app/bins/[id]/page.tsx` the
1 s regenerate effect's dependency list omits `channels`, and `generationKey` — the dedupe
string that decides whether a rebuild is needed — omits it too. Add, drag, resize, rotate or
delete a channel and `generateBinStl` is never called: the preview still shows the bin
without the slot until an unrelated edit (a tool drag, a depth change, a reload) changes the
key.

This is the same family as m44: an edit that lands in saved state but not in what the user
sees.

## What Changes

- `frontend/src/app/bins/[id]/page.tsx`: `channels` joins `generationKey` (and its memo deps)
  and the regenerate effect's dependency list, so a channel edit changes the key and fires
  the debounced generation.
- `frontend/src/app/bins/[id]/page.channels.test.tsx` (new): three tests on the page with fake
  timers — adding a channel regenerates the STL, dragging one does, removing the last one
  does. Red proof: all three fail on the unpatched page.
- `patches/tracefinity-channel-regenerate.patch` (new, last in the chain);
  `nix/tracefinity.nix` lists it and adds the test path (quoted, it carries `[id]`).

## Capabilities

- **Modified Capabilities**: `specs/tracefinity/spec.md` — the channel requirement gains the
  regenerates-on-edit rule.

## Impact

- Frontend only; no API, schema or STL change.

## Out of scope

- No debounce or generation-policy change: the existing 1 s debounce still applies, the same
  as for a tool or label edit.
- The preview still shows the previous STL while a generation is in flight (the app clears
  `stlUrl` at the start of a build; unchanged here).

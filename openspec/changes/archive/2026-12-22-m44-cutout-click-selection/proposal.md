# Proposal — m44-cutout-click-keeps-selection

## Why

Reported from the bin editor's third step ("Export" page): a finger hole placed earlier cannot
be modified afterwards. Pressing a cutout selects it and a drag moves it, but on release the
selection is gone — the resize grips and the rotate handle disappear, so its rotation and size
are unreachable. The cutout cannot be edited after it is placed.

The cause is the browser's click synthesis. A press on a cutout selects it on `mousedown` and
starts a drag whose `mousemove`/`mouseup` listeners are on `window`. When the pointer is
released the browser dispatches a `click` on the common ancestor of the press and release
targets — for a release over another element that is the `<svg>` canvas, and for a release back
on the cutout inside a tool's `<g>` the tool-group's own `stopClickUnlessText` swallows it only
when the cutout is inside a tool. A bin-level channel is rendered outside every tool group, so
its click reached `handleBackgroundClick`, which clears the selection. Either way the gesture
that had just selected the cutout ended by deselecting it.

## What Changes

- `frontend/src/components/BinEditor.tsx`: a `gestureClickRef` records that a pointer gesture
  (`mouseup` after a press) has just ended; `handleBackgroundClick` consumes that one click and
  returns without clearing the selection. A fresh `mousedown` re-arms it, so a genuine click on
  the empty canvas still deselects.
- `frontend/src/components/BinEditor.cutoutClick.test.tsx` (new): four tests driving the real
  event order — `mousedown` on the cutout, `mouseup` on the window, `click` on the canvas:
  a press-and-release keeps the grips and the rotate handle; a drag-and-release keeps them; a
  clean background click still deselects; a background press with no cutout pressed still
  deselects.
- `nix/tracefinity.nix`: the new test is in the `unit-tracefinity-frontend` vitest list.
- `patches/tracefinity-bin-layout.patch` (or the milestone patch that owns `BinEditor.tsx`)
  regenerated with the fix and the new test, so the patch chain ships both.

## Capabilities

- **Modified Capabilities**: `specs/tracefinity/spec.md` — the bin-view cutout selection
  requirement gains the press-then-click rule.

## Impact

- Frontend only; no API, schema or STL change.

## Out of scope

- The tool editor is not affected: its cutout overlay stops the click and its cutout draw mode
  already ignores the trailing click. The fix is in the bin editor only.

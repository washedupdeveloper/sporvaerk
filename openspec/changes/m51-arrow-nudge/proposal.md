# Proposal — m51-arrow-nudge

## Why

The bin editor's keyboard map (M48) covers tools, text, channel, snap, delete, rotate,
duplicate and deselect, but placement is still mouse-only: the only way to move a tool,
cutout or label is a drag. A one-millimetre adjustment against a wall or a padding gap
currently means a careful drag. Excalidraw and Figma both answer the arrow keys with a nudge
(Shift: a larger step).

## What Changes

- `frontend/src/lib/nudge.ts` (new): `clampNudge(body, delta)` — the drag's translation
  rule as a pure function: a valid body stops at the wall keep-out or the padding gap of
  whichever polygon reaches it first (`clampBodyTranslation`); a cutout that already sticks
  out is pulled back to the wall keep-out (`clampDeltaToWall`, hard limit); a tool that
  already breaks the padding moves freely so it can be nudged out.
- `frontend/src/components/BinEditor.tsx`: the tool-drag and cutout-drag clamps now call
  `clampNudge` (one implementation for drag and nudge); `nudgeSelection(stepX, stepY)` moves
  the selected tool (with its cutouts and interior rings), the selected cutout (channels
  included), or the selected label by the clamped offset, through `onPlacedToolsChange` /
  `onChannelsChange` / `onTextLabelsChange` — so one nudge is one history entry; the
  shortcut switch routes the four arrow keys and Shift to it.
- `frontend/src/lib/shortcuts.ts`: `nudge-left/right/up/down` in `BIN_SHORTCUTS` (arrows,
  Shift for 10 mm), matched in `matchShortcut` before the Shift check; `nudgeStep(e)` (1 or
  10 mm).
- tests: `lib/nudge.test.ts` (new, 5: full step, wall keep-out, padding gap, invalid-start
  tool free, cutout pulled back to the wall); `BinEditor.nudge.test.tsx` (new, 7: tool 1 mm
  with its cutout, Shift 10 mm, wall stop, cutout alone, label, nothing selected, the list
  names the keys); `lib/shortcuts.test.ts` +4 (the four arrows ±Shift, step, modified
  arrows null, table entries).

## Capabilities

- **Added**: `specs/tracefinity/spec.md` — "The arrow keys nudge the selected item".

## Impact

- Frontend only; no API, schema or geometry change. The drag clamps are refactored onto
  `clampNudge` with the same arithmetic (the existing cutout-drag tests pin the behaviour).
- Arrow keys are prevented from scrolling the page only when something is selected.

## Out of scope

- Nudging in the tool editor (its polygon is edited by dragging vertices).
- Snapping the nudge to the grid when Snap is on (a nudge is exact: 1 mm / 10 mm).

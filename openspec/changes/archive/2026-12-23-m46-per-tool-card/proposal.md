# Proposal — m46-per-tool-card

## Why

Tooltrace's sidebar shows a card per placed tool — a small preview, the pocket depth with a
Default chip and reset arrow, plus Duplicate and Delete. sporvaerk's `PlacedToolsCard` only
lists the name and the depth field: a tool cannot be duplicated from the bin editor at all
(there is no duplicate action outside the sketch editor), the user cannot tell two tools
apart that share a name, and deleting a tool means selecting it on the canvas and using the
toolbar's trash button.

## What Changes

- `frontend/src/lib/placedTools.ts` (new): `duplicatePlacedTool(tool, tools, fit, binW, binH)`
  — a copy with a fresh id placed in the first direction (right, below, left, above) that
  holds it at the padding gap to every placed tool and inside the wall keep-out, scanning in
  1 mm steps; `newPlacedToolId`.
- `frontend/src/components/PlacedToolsCard.tsx`: each row gains a thumbnail of the placed
  outline (`data-testid="placed-tool-thumb"`), Duplicate and Delete buttons, and the measured
  thickness label on the depth field.
- `frontend/src/app/bins/[id]/page.tsx`: `handleDuplicateTool` / `handleDeleteTool` through
  `handlePlacedToolsChange` (undo, save and STL regeneration follow), wired to the card.
- tests: `lib/placedTools.test.ts` (new, 5 tests); `PlacedToolsCard.test.tsx` +3;
  `app/bins/[id]/page.test.tsx` +2 (duplicate saved with two tools, delete saved with one).

## Capabilities

- **Added Capabilities**: `specs/tracefinity/spec.md` — "The bin editor lists each placed
  tool on a card".

## Impact

- Frontend only; no API, schema or STL change.
- The card is rendered in the bin editor sidebar; the existing vertical space is unchanged.

## Out of scope

- Renaming a placed tool from the card (names come from the library tool).
- Reordering or grouping the rows.

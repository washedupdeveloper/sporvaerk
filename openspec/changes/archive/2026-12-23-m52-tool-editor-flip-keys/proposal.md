# Proposal — m52-tool-editor-flip-keys

## Why

The tool editor's keyboard map (M49) left the outline-level transforms unbound: flip
horizontal, flip vertical and auto-orient (minimise the bounding box) are icon buttons
only. The cutout dropdown never mentioned the finger notch even though it is the most-used
cutout, and nothing says a cutout can be dragged out anywhere on the tool rather than
across an edge — the trace of tooltrace's "draw a notch anywhere" affordance. The cutout
parameter panel has typed fields but no one-click path back to the standard 40 × 24 mm
printable notch once a length has been dragged.

## What Changes

- `frontend/src/lib/shortcuts.ts`: `flip-horizontal` (Shift+H), `flip-vertical` (Shift+V)
  and `auto-orient` (Shift+A) in `TOOL_SHORTCUTS`; `matchToolShortcut`'s Shift branch maps
  r→rotate-ccw, h→flip-horizontal, v→flip-vertical, a→auto-orient.
- `frontend/src/components/ToolEditor.tsx`: the three keys call `flipAll('horizontal' |
  'vertical')` and `handleAutoRotateWrapped()` — the same handlers as the buttons; auto
  returns false when the page offers no `onAutoRotate` or one is running.
- `frontend/src/components/ToolEditorToolbar.tsx`: `aria-keyshortcuts` + `title · key` on
  the flip and auto buttons (`aria-label` keeps the existing accessible names); the cutout
  dropdown gains a **Finger notch** entry (key N, 44 × 26 mm) and a note that a cutout can
  sit anywhere on the tool, not only at an edge.
- `frontend/src/components/CutoutParamFields.tsx`: for a pill cutout a
  **Printable notch · 40 × 24 mm** button sets Length/Thickness to the finger-slot
  constants (`FINGER_SLOT_LENGTH_MM` / `FINGER_SLOT_THICKNESS_MM`) in one click (shared, so
  the bin editor's panel and the tool editor's panel both get it).
- tests: `lib/shortcuts.test.ts` +2, `ToolEditor.shortcuts.test.tsx` +4 (flip both axes,
  auto-orient + the no-page-handler case, the three aria-keyshortcuts),
  `ToolEditor.test.tsx` (the menu lists the finger notch and the anywhere note),
  `BinEditor.cutoutParams.test.tsx` +1 (the preset sets 40 × 24 · radius 20).

## Capabilities

- **Added**: `specs/tracefinity/spec.md` — "The tool editor's outline transforms have keys";
  "The finger notch is discoverable and the printable size is one click".

## Impact

- Frontend only; the Shift chord set grows, no non-Shift key changes.
- Existing accessible names kept (aria-label on the flip/auto buttons) so the tests that
  query them by name stay unchanged.

## Out of scope

- Keys for the snap grid value, size fields, mirror mode.
- A screenshot-style illustration for the cutouts menu.

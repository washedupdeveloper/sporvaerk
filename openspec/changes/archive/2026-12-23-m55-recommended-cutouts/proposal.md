# Proposal — m55-recommended-cutouts

## Why

The cutout defaults were sized for hands in M19 (24 × 40 mm finger slot for a bare hand or a
work glove; 44 × 26 mm pinch notch for thumb + index pads) but the UI never said so: the
cutout menu showed bare numbers ("40x24mm"), the parameter panel's preset button said
"Printable notch" with no basis, and nothing told a first-time user what the hole was sized
for. A new tool also opens with no guidance about the one cutout nearly every bin needs.

## What Changes

- `lib/recommendedCutouts.ts` (new): `RECOMMENDED_CUTOUTS` — one entry per cutout kind
  (pill, pinch notch, channel, sphere, rounded square) with its size (read from the same
  `lib/cutouts` constants the editors place), the hand it fits (`fits`: "a bare hand or a
  work glove" / "a fingertip" / "no hand in particular"), and the anthropometry behind it
  (`basis`); `recommendationForShape` and `recommendedPatch` helpers.
- `lib/cutouts.ts`: `SPHERE_RADIUS_MM = 15`, `ROUNDED_SQUARE_MM = 20` named; `ToolEditor`'s
  click defaults read them.
- `components/CutoutCoach.tsx` (new): first-run coach on a tool with no cutout — "Start with
  a finger notch — the recommended notch is 44 × 26 mm, it fits a bare hand or a work glove"
  with a `?` tooltip for the number, **Add the recommended notch** (drops it and dismisses)
  and **Not now**; dismissal is remembered (`sporvaerk:cutout-coach-dismissed`).
- `ToolEditorToolbar.tsx`: the cutout menu shows the recommended sizes from the table, each
  item's title carries the basis, and a note says the sizes are the recommended defaults for
  a bare hand or a work glove, free to change.
- `CutoutParamFields.tsx`: for each shape the panel shows **Use recommended · <size>**, a
  line "Fits a bare hand or a work glove" and a `?` with the basis (the bin editor passes the
  channel recommendation for a channel).
- tests: `lib/recommendedCutouts.test.ts` (new, 4), `CutoutCoach.test.tsx` (new, 4),
  `ToolEditor.coach.test.tsx` (new, 4), `BinEditor.cutoutParams.test.tsx` +2 and the preset
  query renamed to "Use recommended", `ToolEditor.test.tsx` menu test extended.

## Capabilities

- **Added**: `specs/tracefinity/spec.md` — "Cutout defaults are named recommended sizes with
  the hand they fit"; "A first-run coach offers the finger notch".

## Impact

- Frontend copy, constants and one new dismissible coach. Nothing is restricted: every size
  stays draggable and typeable; the coach hides for good after either button.
- Visible label change: the panel button reads "Use recommended · <size>" (was "Printable
  notch · 40 × 24 mm").

## Out of scope

- A glove/bare-hand size *toggle* (two presets per cutout) — the single recommended size
  already covers both hands and the panel takes any number.

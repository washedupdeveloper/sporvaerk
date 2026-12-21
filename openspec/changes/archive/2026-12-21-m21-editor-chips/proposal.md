# Clearance preset chips and a finger-notch quick-add

## Why

Two moves repeat on every bin and every tool: choosing a clearance and placing a finger notch.
Today the clearance is a bare slider (`cutout_clearance`, 0-5 mm, default 1.0) with no sense of
what "1 mm" means in practice, and a notch has to be armed from the Cutout menu and then drawn
by drag. Tooltrace's designer puts named offset chips in the rail and a one-click "Finger
Notch" entry in the shapes palette; this takes both ideas into the Tracefinity flow.

## What Changes

- `frontend/src/components/BinConfigurator.tsx`: `CLEARANCE_PRESETS` — Snug 0.5, Standard 1.0,
  Loose 2.0, Roomy 3.0 mm — as chips under the Clearance slider (`aria-pressed` on the match,
  mm and hint in the title, click writes `cutout_clearance`); the slider stays.
- `frontend/src/components/ToolEditorToolbar.tsx` + `ToolEditor.tsx`: a "Finger notch" toolbar
  chip (`onAddFingerNotch`) that appends a 40 x 24 mm stadium at the outline's bounding-box
  centre, selects it, switches to Select mode, one history step; the Cutout menu's Pill entry
  now names 40 x 24 mm.
- tests: `BinConfigurator.clearance.test.tsx` (chips write the value, active chip marked);
  `ToolEditor.test.tsx` (notch dropped at (10, 10) 40 x 24, panel open on it).
- `patches/tracefinity-editor-chips.patch`; docs `docs/usage-tracefinity.md`, DECISIONS rows,
  MILESTONES M21, spec delta.

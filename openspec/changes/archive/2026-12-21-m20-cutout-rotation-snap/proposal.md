# Cutout rotation snaps to quarter turns

## Why

The bin editor already snaps a tool's rotation to 0/90/180/270 within 7 degrees, but a
cutout's rotation handle in the tool editor and the pill drawn with a drag are completely
free — a nominally horizontal slot ends up at 1.7 degrees, and the pill drawn along an axis
still has to be straightened by hand.

## What Changes

- `frontend/src/components/ToolEditor.tsx`: the rotate-hole drag snaps `origRotation + delta`
  with `snapRotationDegrees` (7 degree window), Shift keeps the raw value; the drawn pill's
  angle is snapped by `cutoutFromDrag(..., { snapAngle: !e.shiftKey })`.
- `frontend/src/lib/cutouts.ts`: `cutoutFromDrag` takes `{ snapAngle?: boolean }` and snaps
  the pill's rotation to a quarter turn inside the same window.
- tests: `cutouts.test.ts` (quarter-turn snapping cases, outside the window, snapped off);
  `ToolEditor.test.tsx` (rotate-handle drag to 88 degrees → 90, Shift → 88).
- `patches/tracefinity-cutout-snap.patch`; docs `docs/usage-tracefinity.md`, DECISIONS,
  MILESTONES M20, spec delta; `docs/research/tooltrace-ux-notes.md` adds the tooltrace
  designer observations.

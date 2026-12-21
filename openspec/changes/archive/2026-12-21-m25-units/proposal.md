# A length-unit preference (mm / in) for readouts

## Why

tooltrace has a global mm/in switch; sporvaerk's readouts are millimetres only. People who
think in inches (or who model in inches and print in mm) had to convert by hand.

This is deliberately a **readout** unit: the stored values, the editable fields (cutout
length and thickness, outline size, depth, snap grid) and every backend figure stay in
millimetres, so nothing is rounded on the way into a model. The readouts follow the choice.

## What Changes

- NEW `frontend/src/lib/units.ts`: `LengthUnit`, `MM_PER_INCH = 25.4`, `mmToUnit`,
  `unitToMm`, `formatLength` (`42 mm` / `42.5 mm` / `1.65 in`), `formatSize`
  (`210 x 168 mm` / `8.27 x 6.61 in`), `getLengthUnit` / `setLengthUnit` (localStorage
  `sporvaerk.units`, default mm, dispatches `sporvaerk:units`).
- NEW `frontend/src/hooks/useLengthUnit.ts` (state follows the units and storage events) and
  `frontend/src/components/UnitToggle.tsx` (an `mm` / `in` two-button group with
  `aria-pressed`, tooltip "Show readouts in millimetres / inches").
- `frontend/src/app/bins/[id]/page.tsx`: the toggle beside the Dimensions heading; Width,
  Depth, Height and the padding/wall line now go through `formatLength`; the canvas footer
  bin size through `formatSize`.
- tests: `lib/units.test.ts` (4), `components/UnitToggle.test.tsx` (2).
- `patches/tracefinity-units.patch`; docs `docs/usage-tracefinity.md`, DECISIONS row,
  MILESTONES M25, spec delta.

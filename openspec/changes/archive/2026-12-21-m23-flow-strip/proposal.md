# A flow strip: Tools › Layout › 3D › Export

## Why

tooltrace keeps its three steps visible at the top of the designer, so the user always knows
where they are. The bin editor has no such reading: the library strip, canvas, 3D preview and
the Export button are all there, but nothing says what is done and what is next.

## What Changes

- NEW `frontend/src/components/FlowStrip.tsx`: Tools › Layout › 3D › Export with each step
  done (check), current (accent, `aria-current="step"`) or pending, derived from
  `placedCount`, `generated` (STL exists) and `canExport` (exports available). A reading of
  the state, not a gate — the bin editor stays freely editable.
- `frontend/src/app/bins/[id]/page.tsx`: the strip in a thin bar above the library strip.
- tests: `FlowStrip.test.tsx` (empty → Tools current; tools placed, generating → Layout
  current; generated → Export current).
- `patches/tracefinity-flow-strip.patch`; docs `docs/usage-tracefinity.md`, DECISIONS row,
  MILESTONES M23, spec delta.

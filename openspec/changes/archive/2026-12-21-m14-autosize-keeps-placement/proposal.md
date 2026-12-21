# Auto-size resizes the grid around the placed tools, never the tools

## Why

With auto-size on, releasing a drag ran a centring pass: the required grid was derived from
the bounding-box span, the grid was set from it, and the whole layout was shifted so the
bounding box was centred in the bin. A tool dropped against the padding boundary (the yellow
dashed line) was therefore pulled back off it on release, and moving one tool shifted every
other tool the owner had not touched.

## What Changes

- `frontend/src/lib/constants.ts`: `requiredGridUnitsForExtent(extentMm, marginMm,
  halfGridBase)` sizes the grid from a layout's far extent from the bin origin plus the wall
  margin (not from the bounding-box span plus two margins).
- `frontend/src/app/bins/[id]/page.tsx`: auto-size uses the extent helper with
  `requiredWallMarginMm(config)` and only sets the grid; the recentring pass is gone, so a
  released tool stays where it was dropped and other tools do not move.
- tests: `gridSize.test.ts` covers the new helper (a tool against the padding limit adds no
  unit; a hair past it does); `page.test.tsx` (now run by `unit-tracefinity-frontend`) proves
  a hand-placed, off-centre tool is saved unchanged with auto-size on.
- docs `docs/usage-tracefinity.md`, DECISIONS D24, MILESTONES M14, spec delta.

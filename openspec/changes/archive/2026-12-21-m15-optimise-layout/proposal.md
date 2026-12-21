# Most efficient layout: the smallest container, wide or tall

## Why

Nest tools runs one greedy pass: the largest tool takes the best rotation, then the others
slide in, and the grid is whatever that pass lands on. For three tools it leaves a 4×4
(16 cells) bin where a 5×3 (15 cells) packing exists, and it cannot be asked for a wide or a
tall container — the shape is whatever the greedy pass produced.

## What Changes

- `backend/app/services/nesting.py`: `optimise_placed_tools` scans container sizes from the
  fewest cells up (then perimeter, `grid_x`, `grid_y`) and keeps the first box the pockets
  pack into with a bounded bottom-left backtracking packer. The padding is kept as the rib
  between the pockets and from the pocket to the wall, the constraint shape is the cut pocket
  united with the outline grown by clearance, and the box keeps the auto-size margin. The
  orientation is `wide` (`grid_x >= grid_y`) or `tall` (`grid_y >= grid_x`). When the search
  runs out of budget or nothing fits, the nest layout is returned, turned a quarter turn if
  its grid has the other shape.
- `backend/app/api/routes.py`: `POST /api/bins/{id}/optimise` (optional `padding`,
  `orientation`) sharing the layout inputs and writer with `/nest`; `NestBinRequest` gains
  `orientation: Literal["wide", "tall"] | None`.
- `frontend`: `optimiseBin(binId, padding, orientation)`; the sidebar gets a Wide/Tall choice
  and an **Optimise layout** button under Nest tools; the page adopts the returned layout.
- tests: backend unit tests (smaller container than nest, orientation, padding rib and wall,
  determinism, half-grid snapping, the fallback, schema bounds), the sidebar control test,
  and the e2e block on the live fixture bin; `tracefinity-surface` greps Optimise layout.
- docs `docs/usage-tracefinity.md`, DECISIONS D25, MILESTONES M15, spec delta.

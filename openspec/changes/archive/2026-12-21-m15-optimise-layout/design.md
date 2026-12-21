# Design — m15-most-efficient-layout

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The optimiser **scans container sizes** in the order (cells, `grid_x + grid_y`, `grid_x`, `grid_y`) and keeps the first box the pockets pack into, instead of tightening one greedy layout. | Reusing `nest_placed_tools` and scoring its result (it cannot see a tighter container the greedy order misses: 3 tools → 4×4 16 cells where 5×3 15 cells exists); multi-start over every tool order and first rotation (24 orders × 4 rotations on 3 tools took ~10 s; combinatorially worse on 4+ tools). | `unit-tracefinity-nesting` `test_optimise_finds_a_smaller_container_than_nest`: optimise 5×3 = 15 cells vs nest 4×4 = 16. |
| D2 | Feasibility of a candidate box is a **bounded bottom-left backtracking** pack on contact positions (box edges, touching and edge-aligned placed pockets), per-box budget 4000 placements, 60000 across the scan — deterministic (a counted budget, not a clock). | A 2 mm lattice per candidate (too slow on 25×25 grids); a time budget (non-deterministic). | Determinism test + e2e `optimise layout is deterministic`; timings on 2–4 rect tools 0.01–0.19 s. |
| D3 | The constraint shape is the **cut pocket united with the outline grown by clearance**, and the box leaves `AUTOSIZE_MARGIN_MM` (0.5 mm) inside the grid, like `grid_for` does. | Packing the smoothed pocket alone (the outline grown by clearance can stick ~0.4 mm past it, so the canvas' outline padding check failed: e2e `optimise layout keeps the padding from the wall` FAILED on the first run); packing flush to the wall (then the grid the optimiser picks is not the grid `grid_for` accepts for that span, and auto-size would grow it by a unit). | e2e `optimise layout keeps the padding from the wall` PASS after the change; unit `test_optimise_keeps_the_padding_as_a_rib_and_from_the_wall`. |
| D4 | `orientation` is the container's shape: `wide` accepts only grids with `grid_x >= grid_y`, `tall` only `grid_y >= grid_x` (a square satisfies both). It is a filter on the candidates, not a post-hoc transpose. | Rotating the result after an unrestricted scan (a tall layout of the transposed tools is not the same set of pockets; and the anchor differs). | `test_optimise_keeps_the_requested_container_shape`; e2e `wide and tall hold the tools in the same number of cells`. |
| D5 | When no box fits (or the budget runs out) the optimiser **falls back to the nest layout**, turned a quarter turn when its grid has the other shape. | Raising 422 (a bin Nest can pack would fail Optimise); returning the nest layout unturned for a `tall` request (breaks the shape contract). | `test_optimise_falls_back_to_the_nest_layout_in_the_requested_shape` (`node_budget=0` → 3×5, 15 cells). |
| D6 | The optimise endpoint **shares** `_layout_inputs` / `_apply_layout` with `/nest` and takes the same request model (`NestBinRequest` plus `orientation`), storing the padding either way. | A second input builder (the pocket/rotation rules drifted in m13 exactly this way). | `unit-tracefinity-nesting` (all 13 pre-existing nest tests unchanged and passing) and the e2e nest block, unchanged. |

## Notes

- The optimiser never moves tools except as part of applying a layout, same as Nest: the
  returned placements are saved like a hand edit.
- `_centred_results` is factored out of `nest_placed_tools` so both packers centre and report
  identically — no behaviour change for Nest.
- The sidebar's Wide/Tall state is local to `BinConfigurator` (default `wide`); the padding
  comes from the same slider, stored on the bin as `nest_padding`.

# Design — m14-autosize-keeps-placement

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | Auto-size sizes the grid from the layout's **far extents from the bin origin** plus the wall margin (`requiredGridUnitsForExtent(maxX, inset + clearance + padding)`), not from the bounding-box span plus two margins. The tools are never moved by auto-size. | Recentring the layout in the grid (the original upstream behaviour: a tool released against the padding boundary jumps back, and every other tool moves); deriving the grid from the span without recentring (a layout off the origin no longer fits). | `page.test.tsx` `keeps a hand-placed tool where it is when auto-size is on` — failed with the old recentring block (points shifted), passes now; `gridSize.test.ts` extent cases. |
| D2 | A tool dragged flush against the padding limit must not add a grid unit: the extent helper subtracts a 1e-6 mm slack before `ceil`. | `ceil(extent + margin)` (a tool at exactly `grid*unit - margin` rounds up and the bin grows a unit on release). | `requiredGridUnitsForExtent(210 - 12.6, 12.6, false) === 5`; `+0.01` → 6. |
| D3 | `binFitMargin` stays for **adding** a tool (the add path centres the new tool in the bin it sizes), and keeps `2·(inset + clearance + padding) + 0.5`; only the steady-state auto-size moved to the extent form. | Rewriting the add path too (a centred tool needs margins on both sides; the add path has no placement to preserve). | `binPadding.test.ts` and `gridSize.test.ts` unchanged and passing. |

## Notes

- `requiredGridSize` now returns only `{ x, y }`; the `minX/minY/maxX/maxY` fields existed only
  for the recentring pass.
- A grid that shrinks under the layout can only trim where no tool sits beyond the wall margin,
  because the extent is `maxX + margin`.

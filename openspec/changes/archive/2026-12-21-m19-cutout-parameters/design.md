# Design — m19-cutout-parameters

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The gizmo is sized in **CSS pixels** from the rendered canvas: `unitsPerPx = max(zvbW / pxWidth, zvbH / pxHeight)` (a ResizeObserver on the svg), corner handles 6 px radius, rotation handle 10 px, stem 16 px, outline rotation zones 16 px with 6 px padding. | Keeping `s = zvbW / 800` (handle radius = 10·zvbW/800 units: on a 1900 x 1000 px canvas, 15 px in radius / 30 px across, measured on the screenshot: 47 px handles next to an 85 px pill); fixed units (big on a zoomed-out viewBox). | Live before: handles 47 px vs 85 px pill thickness in Storm's screenshot; live after: 6 px radius handles. |
| D2 | The press draws **no draft**; the draft appears from the drag (≥ 2 mm) and is exactly the shape the release places; a press released without a drag commits the default at the press point on mouseup (no separate click path). | Pressing with the default-size draft (what M18 did: a 40 x 20 mm pill appears, then shrinks to the dragged size on the first mousemove — "far bigger than it is when I let go"); press with a degenerate dot. | `ToolEditor.test.tsx` `shows no draft cutout on the press, only from the drag` (0 rects on mousedown), `places the default pill on a click without a drag` (40 x 24). |
| D3 | The selected cutout gets a **parameter panel**: Length/Thickness (pill), Width/Height (rounded square / rectangle), Corner (rounded square, mm, 20 % default), Radius (sphere / cylinder), Side (square), Rotation (rectangular shapes). `NumericInput` with `commitOnBlur={false}` → Enter commits, clamped; a Width/Height edit also sets `radius = max(w, h) / 2`; the edit mirrors to the symmetry partner; one history step. | Drag-only sizing (upstream issue #288: exact finger-hole size); a separate modal; editing on blur (a drag snapshots the outline on mousedown, before blur, as the outline Size fields document). | Five inspector tests in `ToolEditor.test.tsx`; `unit-tracefinity-frontend` 18 files/N tests. |
| D4 | `FingerHole.corner_radius` is an optional mm field, clamped to half the short side; `None` keeps the 20 % default; `ScaledFingerHole` carries it (the #214 field-survival guard walks `model_fields`). | A percentage field (ambiguous on non-square dims); a separate shape per corner size. | `test_rounded_square_corner_radius_is_parametric` (10 mm corners on 20 x 20 = circle area; 0 = square), `..._is_clamped_to_half_the_short_side`; `test_finger_hole_fields_survive.py` (upstream) still walks every field. |
| D5 | **Glove-ready finger-slot default: 24 mm thick x 40 mm long** for the pill (and the drag thickness). 24 mm clears a 95th-percentile adult finger (~18.3 mm index/middle) with a work glove on (~+4 mm of leather and clearance: J. Eng. Design & Tech. hand table: index 95th 17.75, middle 18.28, thumb 18.83 mm), and a bare finger still hooks the slot; 40 mm of length gives the fingertip pad room to pull up and under. The parameters let anyone size for their own fingers or heavier gloves. | 20 mm (tight for a work glove: a 18.3 mm finger + 4 mm glove = 22.3 mm); 30 mm (bare fingers rattle, wastes pocket length); a bare-hand-only default. | `cutoutFromDrag('pill', 0, 0, 5, 0).width === 24`; the click default `40 x 24`; `test_tool_editor_click` expectations. |

## Notes

- The `HoleField` helper wraps `NumericInput`; the field titles carry the unit and the commit
  hint (`Type a size and press Enter.`).
- The panel keeps the shape label (`cutoutShapeLabel`) as its heading; the old read-only
  `rotation: 45deg` line is gone (the Rotation field shows it).
- Symmetric edits: `editHole` reflects the partner's x/y, copies radius/width/height/
  corner_radius and negates its rotation, as the drag resize does.
- Doc note for the user: the palettes and the generator clamp; nothing changes in the saved
  schema for older shapes (corner_radius stays null).

# Design — m41-measure-snap-to-tool-outline

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The outline is found in the browser from the photo itself: a border-seeded flood fill with a 24 RGB step tolerance marks the backdrop; the rim of the foreground region(s) at least 25 % of the largest region is the outline. A border pixel seeds the fill only when it is within 48 RGB of the border's median colour, so a tool cut off by the frame edge does not become "backdrop". | Asking the backend for the tracer's mask before scaling (tracing needs a scale first — circular; and the saliency model takes 1-6 s and 224 MB of weights); a fixed rectangle or bounding box (the user needs the real edge, not a box: a box side is not the tool's edge where the tool is curved). | Measured on the user's screenshot (1692 x 1180, uniform dark backdrop, tool not touching the edges): foreground 11.3 % of the frame, bbox 50..1646 x 51..1125, rim points on the tool edge. `toolOutline.test.ts`: uniform colour returns null; almost-all foreground returns null; a gradient backdrop still counts as backdrop; a tool touching the frame edge is kept; a speck is dropped, a second piece kept. |
| D2 | The outline is drawn as a dotted silhouette (`strokeLinecap="round"`, `strokeWidth = 3 / zoom`, opacity 0.6, `data-testid="tool-outline"`); the snap radius is 14 screen px converted to photo pixels through `displayScale * zoom`, so it feels the same at every zoom. | A smooth SVG path through the rim (thousands of points, no cheap distance query; the user wants "a flush line I can snap to", not a curve); snapping always on without a visual cue (the user cannot see what it snapped to). | `ReferenceScaleEditor.test.tsx`: the outline path is in the DOM; a handle dropped 4 px off the rim at (40, 20) lands exactly on (40, 20); a drop 40 px from every rim point keeps the pointer position. |
| D3 | The editor owns the snap (`ImageHandleEditor` gains `snapToToolOutline`), `ReferenceScaleEditor` opts in; `PaperCornerEditor` and the paper corners do not. Both the trace Measure step and the thickness dialog use `ReferenceScaleEditor`, so both get the snap with one change. | A second copy in each dialog (two copies of the drag code, the M38 core rule); snapping the paper corners too (their target is the sheet edge, not a tool). | `ReferenceScaleEditor.test.tsx` (the component both consumers render); the outline never appears in `PaperCornerEditor`. |

## Evidence

- Outline reader: `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` →
  35 files / 262 passed, including `src/lib/toolOutline.test.ts` (8 tests) and
  `src/components/ReferenceScaleEditor.test.tsx` (2 tests).
- The `ReferenceScaleEditor.test.tsx` harness mimics the page: the editor raises the default
  pair, the harness stores it and hands it back as `points`; a drag from (70, 100) to (44, 23)
  (4 px off the rim at (40, 20)) is reported as `{ x: 40, y: 20 }`; a drag to (100, 100)
  (40 px from every rim point) is reported as `{ x: 100, y: 100 }`.

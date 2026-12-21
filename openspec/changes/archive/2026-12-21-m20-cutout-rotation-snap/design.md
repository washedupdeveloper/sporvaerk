# Design — m20-cutout-rotation-snap

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The cutout rotation handle snaps with `snapRotationDegrees` — the bin editor's 7 degree quarter-turn magnet (`lib/rotation.ts`) — and Shift keeps the raw angle. | No snapping (free angles only, inconsistent with the bin editor's tool rotation); a wider window (changes the established feel). | `ToolEditor.test.tsx` `snaps a dragged rotation to a quarter turn near 90 degrees` (88 -> 90) and `frees the dragged rotation while shift is held` (88). |
| D2 | Drawing a pill snaps its angle to a quarter turn inside the same window: `cutoutFromDrag(mode, x1, y1, x2, y2, { snapAngle })`, the caller passes `!e.shiftKey`. | Snapping only the handle (a pill drawn at 1.7 degrees would need a second step); snapping inside the component (the pure function stays testable). | `cutouts.test.ts` `cutoutFromDrag quarter-turn snapping` (1.7 -> 0, 88.3 -> 90, 178.3 -> 180, 271.7 -> 270, 11.3 unchanged, `snapAngle: false` -> 1.72). |
| D3 | The typed Rotation field is not snapped. | Rounding typed input to 90 (the field is for exact values). | `ToolEditor` inspector test `types a rotation` (45 stays 45); existing behaviour unchanged. |

## Notes

- `cutoutFromDrag`'s new option defaults to snapping on; the pill only, because the other
  shapes have no angle from a drag.
- Normalisation uses `normaliseDegrees` so -90 reads as 270.

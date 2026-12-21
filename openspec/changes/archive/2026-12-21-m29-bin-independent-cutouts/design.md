# Design — m29-bin-independent-cutouts

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | A cutout is **selected and dragged from the canvas** in the bin editor: press selects + starts `{ type: 'hole', toolId, holeId, startX, startY, origX, origY }`, the move updates that one hole's `x`/`y` (`snapToGrid` when Snap is on) and leaves the tool's `points`, `interior_rings` and all other holes alone. | Moving the whole tool (what happened before — the complaint); a separate "holes" layer panel (more UI for the same result). | `BinEditor.holeDrag.test.tsx` `drags one cutout alone` (h1 60,40 → 70,45; h2 90,50; points equal). |
| D2 | **No padding clamp on a cutout drag** (padding constrains tool outlines; a notch may straddle a pocket edge or sit in the rim) | clamping with `clampTranslation` (would pin a notch to the tool's keep-out, which is where the pinch notch sits by design). | test drags a cutout past x = 70 freely; M27 notch straddles the outline. |
| D3 | The selected cutout keeps its depth override field and gains a **Remove cutout** button (`aria-label="Remove cutout"`) that deletes only that cutout from its tool. | reuse the tool's Remove button (deletes the whole tool — wrong target); keyboard-only delete (undiscoverable). | `BinEditor.holeDrag.test.tsx` `selects the cutout and removes only it — the tool stays` (holes `['h2']`, points unchanged). |
| D4 | Cutouts stay stored on their placed tool (`finger_holes`, bin-space mm) — so a tool drag still carries them (existing behaviour) and the backend is unchanged. A hole that must outlive its tool (shared channel) is a bin-level object in M30 instead. | a bin-level `cutouts` list for per-tool notches too (bigger model change, not needed to get independent control). | no backend change in this patch; existing M14/M19 drag-with-tool code untouched. |

## Deferred

Resize / rotate handles for a cutout in the bin view (size and shape remain editable in the
tool editor); the shared channel (M30, pending the wrenches photo).

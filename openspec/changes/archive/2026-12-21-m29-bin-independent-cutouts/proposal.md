# Independent cutouts in the bin editor

## Why

The owner asked: "Now that I have placed the finger slot/hole on the tool, is there any way
to make it possible to move/modify in the 'bin' view, independently of the tool itself? ...
Each hole being its own independent body? I would like full fine-grained control in the bin
view, instead of strictly being able to move ALL at once."

The tool editor already treats each cutout as its own object, and the bin editor already
selected a cutout on click (to show its depth override), but a cutout could only be changed
together with its tool: no drag, no delete.

## What Changes

- `frontend/src/components/BinEditor.tsx`:
  - `handleHoleMouseDown`: pressing a cutout selects it and starts a `hole` drag
    (`{ type: 'hole', toolId, holeId, startX, startY, origX, origY }`).
  - the move handler moves that cutout only — centre snapped by `snapToGrid` when Snap is on,
    no padding clamp (a cutout may straddle a pocket edge and padding is about tool outlines),
    the tool outline and every other cutout untouched.
  - `handleDeleteHole`: removes only the selected cutout; wired to the toolbar as
    `onRemoveHole`.
- `frontend/src/components/BinEditorCanvas.tsx`: `onHoleClick` → `onHoleMouseDown`.
- `frontend/src/components/BinEditorToolbar.tsx`: the selected-cutout row gains a Remove
  cutout button (Trash2, `aria-label="Remove cutout"`) beside the depth field.
- tests: NEW `BinEditor.holeDrag.test.tsx` (2 tests: drag h1 alone, h2 and the outline
  unchanged; remove the selected cutout only).
- `patches/tracefinity-bin-independent-cutouts.patch`; docs, DECISIONS row, MILESTONES M29,
  spec delta.

## Notes / not in this stage

- **Resize and rotate in the bin view**: dragging moves a cutout now; resizing or rotating it
  in the bin editor would need the same handles the bin gives a tool (corner handles, rotate
  handle). Left out — the tool editor is still where a cutout's size/shape is set. Say the
  word and it goes in next.
- **Holes surviving the tool**: cutouts are stored on the placed tool (`finger_holes`), so a
  cutout that should outlive its tool (the shared channel across several tools, M30) is a
  bin-level object instead; that is still the next milestone, pending the wrenches photo.
- Padding still applies to the tool outlines, not to a cutout's position.

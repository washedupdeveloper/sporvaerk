# Per-tool depth card, and a depth field that says Default

## Why

`depth_override` exists per placed tool and per hole, but the control only hinted at the
inherited value through an empty placeholder and offered reset as a bare `×`. There was
nowhere to see the pocket depths of all placed tools at once — tooltrace's per-tool cards
make the "Default vs. overridden" state obvious and give one place to reset.

## What Changes

- `frontend/src/components/BinEditorToolbar.tsx`: `DepthInput` exported; when the value is
  null it shows a `Default` chip whose title names the inherited millimetres, and once set a
  reset-arrow button labelled `Reset depth to the bin default (<mm> mm)` instead of the `×`.
  Both the selected tool's depth and the selected hole's depth get this.
- NEW `frontend/src/components/PlacedToolsCard.tsx`: one card per placed tool in the bin
  sidebar — the tool's name and the same `DepthInput`; typing commits
  `onSetDepthOverride(placedToolId, mm)`, the reset writes null; empty state text.
- `frontend/src/app/bins/[id]/page.tsx`: `handleToolDepthOverride` (maps `depth_override`
  into `placedTools` through `handlePlacedToolsChange`) and the card below Dimensions.
- tests: `PlacedToolsCard.test.tsx` (4), `BinEditorToolbar.depth.test.tsx` (+1: Default chip,
  no reset while inherited, reset click writes null).
- `patches/tracefinity-depth-card.patch`; docs `docs/usage-tracefinity.md`, DECISIONS rows,
  MILESTONES M22, spec delta.

# Proposal — m58-cutout-depth-in-panel

## Why

The owner asked for the cutout depth to sit with the other typed fields: "I want to move the
cutout depth over to the other text fields, so they are together. Currently it is in the tool
bar, at top - but the other 3 are in the element popup, where I believe this belongs, too."

A selected cutout already opens a small parameter panel at the right edge of the canvas with
Length/Thickness (pill), Width/Height/Corner (rounded square), Side (square), Radius (sphere)
and Rotation. The cutout's depth was rendered in the toolbar's cutout block instead, next to
the shape summary.

## What Changes

- `frontend/src/components/CutoutParamFields.tsx`: an optional `depth` prop (value, default,
  max, defaultLabel, resetKey, onCommit); when given, the panel renders the same `DepthInput`
  the toolbar used, in the 2-column grid under the typed fields, with a `?` (HelpTip) naming
  the default and the maximum.
- `frontend/src/components/BinEditor.tsx`: passes `depth` for a selected cutout (tool-level
  cutouts only, not channels): the hole's `depth_override`, its inherited default (the tool's
  override, else measured thickness, else the bin's cutout depth) and `setHoleDepthOverride`.
  The tool editor's use of `CutoutParamFields` passes no `depth`.
- `frontend/src/components/BinEditorToolbar.tsx`: the cutout block's depth row and the
  `selectedHoleToolDepth` / `onSetHoleDepthOverride` props are removed (the shape summary and
  **Remove cutout** stay).
- tests: `BinEditor.cutoutParams.test.tsx` +5 (depth shown, typed, clamped, measured
  default, reset); `BinEditorToolbar.depth.test.tsx` updated (no spinbutton for a hole);
  `BinEditorToolbar.rotation.test.tsx` prop dropped.
- docs: usage lines for the cutout block and its parameter panel; `MILESTONES.md` M58.

## Impact

- No geometry change: the value and its clamping (`clampPocketDepth`, `maxCutoutDepth`) are
  the same; only where the field is drawn.

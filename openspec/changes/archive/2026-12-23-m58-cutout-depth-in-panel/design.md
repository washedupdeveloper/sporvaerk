# Design — m58-cutout-depth-in-panel

## Where the field lives

`CutoutParamFields` is shared by the bin editor's cutout panel and the tool editor's cutout
panel. The depth is a bin concept (an override of the bin's cutout depth), so the field is an
optional `depth?: CutoutDepthField` prop: the bin editor passes it for a selected cutout
(`selection.toolId !== CHANNELS_ID`), the tool editor passes nothing and the panel is
unchanged there.

The control itself is the existing `DepthInput` exported from `BinEditorToolbar` — unchanged
behaviour: placeholder is the inherited default, a `Default` chip shows while the value is
null, the reset button clears the override, typing clamps to `maxCutoutDepth`.

## What was removed from the toolbar

The cutout block in `BinEditorToolbar` keeps the shape summary (`pill 44x26mm`, ...) and the
**Remove cutout** button. `selectedHoleToolDepth` and `onSetHoleDepthOverride` are no longer
its props: the depth moved with its rules, so the toolbar keeps no copy.

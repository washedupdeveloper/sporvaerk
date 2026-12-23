# Proposal — m54-help-tips-fluid-layout

## Why

The user likes the plain-language "?" explanations and wants them wherever an option needs
a word of context — today the "?" only exists inside the bin configurator (and is an `i`
glyph in a span that cannot take focus). The app also renders at fixed pixel sizes: the
tool editor's panel columns are 280 + 240 px, the bin sidebar 280 px, and the full-bleed
pages size themselves with `100vh` (which includes the mobile browser chrome).

## What Changes

- `components/HelpTip.tsx` (new): the "?" as a focusable button (`aria-label="About <option>"`)
  with the explanation in a `role="tooltip"` element shown on hover and on keyboard focus.
  BinConfigurator drops its private HelpTip and uses this one (the `i` becomes a `?`).
- "?" added to: the bin page's Dimensions rows (Width, Depth, Height, Padding — replaces the
  Padding row's raw `title`), the 3D preview header, and the flow strip ("About the flow").
  The configurator's toggles become `role="switch"` with `aria-checked`/`aria-label`.
- `app/globals.css`: `--tool-left-col: clamp(220px, 19vw, 330px)`,
  `--tool-right-col: clamp(190px, 16vw, 270px)`, `--bin-sidebar-w: clamp(250px, 19vw, 360px)`.
  The tool page's two columns and the bin sidebar read them; `ToolEditor`'s toolbar band uses
  `left-[calc(var(--tool-left-col,280px)+50px)] right-[calc(var(--tool-right-col,240px)+28px)]`
  so it stays between the columns at any width.
- `app/tools/[id]/page.tsx`, `app/trace/[id]/page.tsx`: `100vh` → `100dvh`.
- tests: `HelpTip.test.tsx` (new, 2); `FlowStrip.test.tsx` +1; `bins/[id]/page.test.tsx` +1
  (the "?" set and the panel-help text) and its width assertion updated to the variable;
  `tools/[id]/page.test.tsx` +1 (columns read the variables; the page uses `100dvh`);
  `ToolEditor.shortcuts.test.tsx` +1 (band reads the same two variables);
  `BinConfigurator.depth.test.tsx` queries the toggle as a `switch`.

## Capabilities

- **Added**: `specs/tracefinity/spec.md` — "Every option with a caveat carries a ? that
  explains it"; "Panel and sidebar widths follow the window".

## Impact

- UI text and CSS only. The toggle's role changes button → switch (one test query updated).
- `HelpTip` buttons are tab stops: one extra tab per explained option.

## Out of scope

- Fluid type scale (the 11 px labels stay as they are).

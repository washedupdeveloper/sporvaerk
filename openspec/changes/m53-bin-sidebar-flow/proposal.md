# Proposal — m53-bin-sidebar-flow

## Why

The bin editor's settings sidebar is 200 px wide and always open — its cards (configurator,
clearance chips, placed-tool cards) are cramped at that width and it cannot be moved out of
the way on a small window. The flow strip marks the current step but leaves the user to work
out what to do next, and the 3D pane's empty state is a three-word placeholder. The page
height uses `100vh`, and the canvas and 3D preview stay side by side even on a narrow
screen, squeezing both.

## What Changes

- `app/bins/[id]/page.tsx`: the sidebar is 280 px expanded and collapses to a 36 px rail
  with a PanelLeft button (`aria-expanded`, `aria-controls`); the choice persists in
  `localStorage` under `sporvaerk:bin-sidebar`; the page uses `100dvh`; the canvas and 3D
  preview stack on a narrow screen (`flex-col lg:flex-row`, `border-t lg:border-t-0
  lg:border-l`); the 3D empty-state copy names the next action.
- `components/FlowStrip.tsx`: `nextAction(placedCount, generated, canExport)` — "Add a tool
  from the library" / "Arrange the layout — the 3D preview follows" / "Saving the layout…" /
  "Export the bin" — shown beside the steps as `Next: …` (testid `flow-next`).
- tests: `FlowStrip.test.tsx` +3 (the hint text in three states); `bins/[id]/page.test.tsx`
  +3 (collapse to a rail and remember; start collapsed; the preview stacks on narrow).

## Capabilities

- **Added**: `specs/tracefinity/spec.md` — "The bin page's sidebar collapses and the screen
  decides the layout"; "The flow strip names the next action".

## Impact

- Frontend layout and copy only. The Export menu and everything else in the sidebar is
  hidden while collapsed (expanding restores it).
- e2e selectors: the sidebar has a new `data-testid="bin-sidebar"` and keeps all existing
  text nodes when expanded.

## Out of scope

- Fluid `clamp()` widths (a separate change), and the same treatment on the tool editor page.

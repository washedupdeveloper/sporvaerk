# UI design

## What the UI owns

Rendering, input and client-side state for the tool library and the editors that follow.
It does not own any rule: a pocket depth, its step and its clamp are computed by
`sporvaerk-core` on the backend and returned by the API. The UI shows the numbers the API
gives it (`ProfileResponse.depths`); if it ever needs the rule before saving, the API grows
an endpoint rather than the UI growing a second implementation.

## Shape

```
App.svelte              the shell: header (brand, ← Back, Home · Trace · Bin stops), the trace view
                         or the bin view (BinStep owns its settings drawer)
  HomeStep.svelte        the photo uploader, the tool library (per-card name rename, selection for a new bin/tray/foam sheet, saved bins), New bin and the trash panel
  TraceStep.svelte       the trace workbench: canvas over the photo/result, inspector sections Scale/Trace/Outline
  BinStep.svelte         the bin view: collapsible Bin settings drawer (shared Tools checkboxes + active-tool selection, Dimensions/Cutout/Base/Board/Tool groups) beside the 2D layout plane and the 3D view
  SliderField.svelte     one numeric parameter: a range slider beside its typed field and unit
  LayoutPlane.svelte     the 2D plane: grid, placed pockets, drag and quarter-turn handles
  BinViewer.svelte       the 3D view of a generated STL (Threlte + three's STLLoader); its
                         edge overlay comes from lib/viewer.ts
lib/api.ts              fetch wrappers: listTools, createTool, renameTool, setThicknessProfile, the trace calls, the stored bins (listBins, createBin, updateBin, deleteBin), the trash (listTrashed, trashTool, restoreTool, purgeTool, emptyTrash)
lib/nav.ts              pure view navigation: the trail (pushTrail, backFrom), the Back label, the Home · Trace · Bin stops
lib/zoom.ts             pure zoom/pan and content-box pointer mapping
lib/layout.ts           pure 2D layout geometry: grid/inset/placements headers, placed points, turns, clamp, drag
lib/layoutState.ts      the board's transitions: add/remove/upsert a placement, seed, fit vs keep, snap, nudge, the stored-board snapshot and equality
lib/binTools.ts         shared bin tool selection (binnable tools, ticked vs active rows, checkbox/row/remove transitions) and explicit Home/Trace bin-entry descriptors
lib/edit.ts             pure outline point edits (move, add on an edge, delete, vertex hit test, edge midpoints, press target: vertex before edge, cursor per target)
lib/history.ts          undo/redo ring history
lib/shortcuts.ts        the point editor's key table and matcher
lib/outlineActions.ts   pure rules for the action row (one Generate bin control), the candidate picker and the view label
lib/editorTools.ts      the point editor dock: groups, icons, labels, key badges (from shortcuts.ts)
  Icon.svelte           the small lucide-style stroke icons the dock buttons draw
lib/trace.ts, outline.ts, stations.ts, home.ts   the remaining pure helpers
lib/viewer.ts           the 3D edge overlay: edgeOverlay(geometry, mode), recolorOverlay,
                        disposeOverlay, palette
lib/drawer.ts           the drawer sections' summaries, clearance presets, the active chip, the
                        slider spans and the depth ceiling parsed from x-sporvaerk-max-depth-mm
```

The API base is the page origin. In production axum serves both the static assets and
`/api`; in dev Vite proxies `/api` and `/health` to `127.0.0.1:8787`.

## Build and serving

- `packages.ui` (nix/ui.nix) runs `pnpm build` with `pnpmDeps` from `fetchPnpmDeps` and
  installs `dist/` to `$out`. It is its own derivation: a UI edit rebuilds the assets, not
  the Rust binary.
- `sporvaerk --ui-dir <dir>` serves the directory at `/` with an SPA fallback (`index.html`
  for any path that is not a file and not `/api` or `/health`). Without `--ui-dir` the
  binary is API-only.
- `checks.ui-tests` runs vitest; `checks.ui-build` is the package build; the UI is proven
  served by the binary in `checks.backend-smoke` (see backend/docs/design.md).

## Why Svelte 5 + Vite (not SvelteKit, not Datastar)

Datastar is server-driven HTML over SSE; its own docs rule it out for canvas-heavy
primary-UI pages, which the bin editor and the 3D viewer are. SvelteKit would add a Node
server; the flake's requirement is no runtime package manager and one backend process. A
plain Vite SPA builds to static files that axum serves, and Threlte (Three.js for Svelte)
is the 3D viewer layer when it lands.

## Styling

Plain CSS with a few custom properties in `src/app.css`, scoped styles in each component.
No CSS framework: the complexity budget goes to the editors, not the stylesheet.

# ui/

The front end: Svelte 5 + TypeScript + Vite, built to static assets and served by the
`sporvaerk` backend on the same origin. No Node process runs in production.

| Path | Holds |
| --- | --- |
| `src/App.svelte` | the shell: header and stops, the home / trace / bin / foam / tray views |
| `src/components/HomeStep.svelte` | the photo uploader, the tool library and saved bins, the trash panel, the New bin / Foam cut sheet / Gridfinity tray buttons |
| `src/components/TraceStep.svelte` | the trace workbench: canvas, inspector (Scale, Trace, Outline) |
| `src/components/BinStep.svelte` | the bin view: collapsible Bin settings drawer (shared Tools checkboxes + active-tool row, Dimensions, Cutout, Base, Board, Tool), 2D layout plane, 3D view, STL link |
| `src/components/LayoutPlane.svelte` | the 2D plane: grid, placed pockets, drag and quarter-turn handles |
| `src/components/BinViewer.svelte` | the 3D view of a generated STL (Threlte + three's STLLoader) |
| `src/components/FoamStep.svelte` | the Foam cut sheet view: drawer fields, tool pick, manifest summary, DXF/SVG downloads |
| `src/components/TrayStep.svelte` | the Gridfinity tray view: bin fields, tray summary, STL + per-pocket SVGs, the foam sheet built from the tray |
| `src/lib/api.ts` | the only place that knows the backend's URLs and JSON shapes |
| `src/lib/stations.ts` | pure helpers for the profile form (parse stations, format depths) |
| `src/lib/outline.ts` | pure helpers for the outline box and the bin info line |
| `src/lib/binTools.ts` | pure helpers for shared bin tool selection (placed vs active) and Home/Trace bin-entry descriptors |
| `src/lib/drawer.ts` | the drawer groups' summaries and the clearance presets |
| `src/lib/viewer.ts` | the 3D edge overlay (`edgeOverlay`, `disposeOverlay`) |
| `src/lib/samples.json` | three real traced outlines (the legacy install's, scaled) for the demo seed |
| `docs/design.md` | what the UI owns, the rules, and how it is built |

## Develop

```bash
nix develop              # or: direnv allow, once
cd ui
pnpm install             # once (node_modules is gitignored)
pnpm dev                 # Vite on 127.0.0.1:5173, /api and /health proxied to 127.0.0.1:8787
pnpm test                # vitest
pnpm check               # svelte-check (types)
pnpm build               # dist/ (static assets)
```

Run the backend alongside with `cargo run -- --port 8787 --db /tmp/sporvaerk.db` and
`nix build .#ui` (or `pnpm build`) then:

```bash
sporvaerk --port 8787 --ui-dir ui/dist
```

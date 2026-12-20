# tooltrace.ai vs Tracefinity 0.12.0 — comparison and decisions

Sources: `https://www.tooltrace.ai/how-to` (fetched 2026-12-19, full text cached),
`https://www.tooltrace.ai/pricing`, and the Tracefinity upstream issue tracker
(`tracefinity/tracefinity`, state=open, 46 items, 2026-12-19) plus the pinned checkout of
Tracefinity 0.12.0 under `~/projects/.scratch/tracefinity-0.12.0`.

Tooltrace is a closed-source web designer (free tier; "Pro" features work in the designer
but exporting blocks until paid). Tracefinity is MIT, self-hosted, local-model by default.
The ground rules for what follows: sporvaerk only *develops* a gap when tooltrace has it,
Tracefinity 0.12.0 does not, and upstream is **not** actively working it (no open issue
labelled `scope:in-scope` and no open PR).

## Feature matrix

| # | tooltrace | Tracefinity 0.12.0 | Upstream status | Verdict |
| --- | --- | --- | --- | --- |
| 1 | Photo → paper calibration (A4/Letter, click the paper) | Auto corner detection, 4 paper sizes (A4/Letter/A3/Tabloid), click-or-drag corners | `#232` user-defined paper size, `scope:in-scope` (active) | Leave to upstream |
| 2 | Add Tool → click on the tool → AI traces only that tool; add points to refine | One trace pass over the sheet (isnet / birefnet-lite / birefnet-general), pick which polygons to save, edit vertices | No issue; different model pipeline | **Not developed** — trace-all + selective save gets the same result; a prompt-driven model is a new ML surface |
| 3 | Offset presets (0 / 1.5 / 3 / 4.5 mm) | `cutout_clearance` numeric field | — | Already covered |
| 4 | Pocket depth global + per-tool override | `cutout_depth` + `depth_override` on polygon and finger hole | — | Already covered |
| 5 | Per-tool: duplicate, delete, enforce symmetry, angle, depth | Rotate, delete, mirror/symmetric editing (PR #75 merged), `depth_override` | `#275` mirror bug, `scope:in-scope` | Already covered; fix in upstream |
| 6 | **Finger pockets: capsule ("tube with rounded ends")** | Finger holes: circle, cylinder, square, rectangle, filleted rectangle — **no capsule** | No issue exists | **DEVELOPED** — patch in `patches/tracefinity-stadium-finger-slot.patch` (this change) |
| 7 | Exact finger-hole diameter number | Drag to size only | `#288` exact finger-hole size, `enhancement,ux` (unscoped, no PR) | **Not developed now** — separate UX request, not the capsule shape; one change at a time |
| 8 | **Size-check PDF (1:1 print, per tool, rulers, project link)** | None | Closest: `#261` thin fit-test plate of a bin, `enhancement` (unscoped, no PR) | **DEVELOPED** in `outline2foam` (change `foam-print-check`) — `sheet.svg` is now a print page `drawer_h + 22` mm tall with a 100 mm bar (1 mm ticks), a 3 in bar (76.2 mm, ¼ in ticks) and a "PRINT AT 100%" instruction; `sheet.dxf` has no rulers. Not a Tracefinity patch |
| 9 | Foam (Kaizen) mode with DXF / SVG / STEP | Gridfinity only | No foam issue (drawer plans exist but are bin layouts) | **Not in Tracefinity** — `outline2foam` (M2) is our foam path; don't duplicate |
| 10 | Exports STL / 3MF / STEP / DXF / SVG / PDF | STL, 3MF, SVG (per tool) | STEP: PR `#249` open; DXF: no issue | Leave STEP to the PR; DXF comes from `outline2foam` |
| 11 | Pro: Detail mode (slow, finer trace) | Three local tracers incl. `birefnet-general` (GPU) | — | Covered on this host by `birefnet-lite` / `isnet`; GPU tracers not in nixpkgs closure |
| 12 | Pro: Custom shapes (circle / square / rectangle as items) | Cutout shapes exist on a tool; blank bin = PR `#163` open | PR `#163` blank bin generation | Leave to upstream |
| 13 | Pro: Import tools from other designs | Tool library, projects, tool reuse across bins | — | Already covered |
| 14 | Pro: Magnet holes (pattern, diameter, depth) | Magnet holes on by default, diameter/depth configurable | — | Already covered |
| 15 | Pro: Custom grid cell size (42 mm default) | Fixed 42 mm (`GF_GRID`) | No issue | **Not developed** — breaks the Gridfinity standard; half-grid base already exists |
| 16 | Parallax guidance (stand back, telephoto, crop) | Docs say top-down; no height model | `#257` perspective oversizing from a stated height, `enhancement` (unscoped) | Leave to upstream (`#257` is the real fix; our docs copy the photo advice) |
| 17 | Overlap checks that block export (finger pockets, tools) | `#314` generation reports success when a cutout fails, `scope:in-scope` | Active | Leave to upstream |
| 18 | Community library, ratings, tool trading cards | None (single-user, local) | No issue | **Not developed** — out of scope for a local flake |
| 19 | Finger pockets placed from the bin editor | Only from the tool editor | `#167`, `scope:in-scope` (active) | Leave to upstream |

## What this leaves to develop here

1. **Stadium finger slot** (row 6) — the one tracefinity gap with tooltrace parity, no
   upstream issue, and a direct request. Implemented as a local patch on tag `0.12.0`:
   backend schema `FingerHole.shape` gains `"stadium"` (reusing `width`/`height`), a capsule
   profile `_stadium_profile_pts`, a full-depth extruded cutter, chamfer support, and the
   editor mode "Stadium slot (finger)" (default 40 × 20 mm, corner-resize, rotation).
   Upstream PR candidate.
2. **Print-scale check** (row 8) — implemented in `outline2foam` (change `foam-print-check`):
   the SVG page carries 100 mm and 3 in rulers below the panel with a print-at-100%
   instruction; the DXF cut file stays free of them.
3. Everything else is either already in 0.12.0, actively in upstream's `scope:in-scope`
   queue or open PRs, or deliberately outside a local tool-storage flake.

## Verification (this change)

- `nix build .#checks.x86_64-linux.unit-tracefinity-stadium` — 8 passed in 1.25 s
  (schema accepts/refuses, capsule area within 2 %, 40×20 / 20×40 extents, rotation,
  chamfer 42×22, bin volume drops).
- `nix build .#checks.x86_64-linux.e2e-tracefinity` — all scenarios passed; the traced
  fixture bin goes 488,262.3 mm³ → 478,639.1 mm³ with a 40×20 slot straddling the pocket
  edge, watertight both ways (the removed 9,623 mm³ exceeds the 7,142 mm³ capsule because
  the slot overhangs the pocket floor).
- `nix build .#checks.x86_64-linux.tracefinity-surface` — passes, greps the built frontend
  for `Stadium slot`.
- `nix build .#tracefinity-frontend` — the patched TypeScript builds (Next standalone).

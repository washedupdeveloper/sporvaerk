# Gridfinity / shadowfoam tool-storage: landscape, licences, nixpkgs status

Scope: what already exists for (a) scriptable Gridfinity bin generation with custom tool cutouts,
(b) drawer layout planning, (c) shadowfoam / shadowboard foam inserts, (d) which of these are
already in nixpkgs. All facts below come from repo files, nixpkgs sources, or vendor docs fetched
during this session (URLs at the bottom).

Convention: "headless" = can run in a build sandbox with no display server.

---

## 0. Baseline: what Tracefinity already does (and what it does not)

- `tracefinity/tracefinity` — MIT, 812 stars, active (pushed 2026-12-18). Docker image
  `ghcr.io/tracefinity/tracefinity`, local IS-Net tracer by default (min 2 GB RAM, ONNX Runtime
  needs AVX), optional Gemini/fal/Replicate.
- Outputs: **STL and 3MF per bin**, plus **SVG per tool outline**. Bin projects + tool library +
  multi-tool bin layout exist.
- Does **not** exist: no DXF export, no STEP export, no foam/shadowboard sheet packing (no
  drawer-sized foam panel with all pockets laid out), no kerf/clearance offset control, no
  CLI. The readme's own feature list stops at "SVG export — individual tool outlines".

So the gap is not "photo → outline" (solved, and Tracefinity solves it well) and not
"outline → single bin" (also solved). The gap is: **outline(s) → drawer-scale artifact**:
either a multi-pocket foam panel (DXF/SVG at 1:1, with fit allowance and corner relief) or a
layout of bins that fits a measured drawer. That distinction drives every verdict below.

---

## 1. Gridfinity generators (scriptable / headless)

| # | Project | Licence | Language | Arbitrary tool outline? | Output | Headless | Verdict |
|---|---------|---------|----------|--------------------------|--------|----------|---------|
| 1 | [kennetek/gridfinity-rebuilt-openscad](https://github.com/kennetek/gridfinity-rebuilt-openscad) | MIT | OpenSCAD | **Yes** — `cut_move(x,y,w,h){ child() }` subtracts any child geometry from the bin (docs/bins.md). Feed it `polygon()` or `import("outline.dxf")`. | STL, 3MF, AMF, CSG, DXF/SVG (2D) | **Yes** — own test suite shells out: `openscad -D var=val -o out.stl file.scad` (`tests/openscad_runner.py`) | **Use as the bin engine.** MIT, actively maintained, no Python deps. |
| 2 | [wromijn/openscad-gridfinity-block](https://github.com/wromijn/openscad-gridfinity-block) | Apache-2.0 | OpenSCAD | **Yes, by design** — a solid block that subtracts its children: `gridfinity_block([1,1,4], stacking_lip=true, center=true){ ...anything... }` | STL, 3MF | **Yes** | **Best fit for traced polygons.** One-file include, permissive licence, no fork needed. |
| 3 | [ostat/gridfinity_extended_openscad](https://github.com/ostat/gridfinity_extended_openscad) | GPL-3.0 | OpenSCAD | **No** — item holder shapes are parametric (`round`/`square`/`halfround`/`multicard`/custom-rect); no `import()`, no `polygon()` anywhere in the scripts | STL, 3MF | Needs OpenSCAD **dev snapshot**, `manifold` backend, `textmetrics` feature | Skip for outlines. Use only for its niche holders. GPL-3.0 if you redistribute the .scad tree. |
| 4 | [wcscr/pocketry](https://github.com/wcscr/pocketry) | **AGPL-3.0-only** | TypeScript (browser) + Node CLI | **Yes** — the whole point: photo or closed SVG → editable outline → pocket | STL, 3MF (incl. multicolor), SVG, DXF, editable `.pocketry.json` | **Yes-ish** — Node 26 CLI: `npm run export:bin -- --svg tool.svg --object-depth 9 --out exports` (also `--project x.pocketry.json`, `--preview`); local MCP automation | **Closest complete competitor to the whole plan.** Read it before building. AGPL is viral on network use — a blocker if you plan to host a modified copy. |
| 5 | [tharje/gridfinity-solidcraft](https://github.com/tharje/gridfinity-solidcraft) | MIT | Python (generates SolidCraft command scripts) + WASM plugin | Partly — "solid for custom cutouts" means *you* cut it in SolidCraft; no outline import | SolidCraft features → STL/STEP/3MF/OBJ | Only inside SolidCraft (plugin approval hash); `gen/gridfinity.py` writes command scripts | Relevant because you already model in SolidCraft; not a sandbox-friendly generator. |
| 6 | [michaelgale/cq-gridfinity](https://github.com/michaelgale/cq-gridfinity) | MIT | Python / CadQuery | **Yes** — `add_cutout`-style API; boxes/inserts with custom cuts | **STEP**, STL | Yes (pure Python) | Best route to **STEP** output. CadQuery is *not* in nixpkgs (see §2) → pip/venv, network. |
| 7 | [Ruudjhuu/gridfinity_build123d](https://github.com/Ruudjhuu/gridfinity_build123d) | MIT | Python / build123d | Compartments + `Bin`/`Base` primitives; outline via custom `Sketch` | **STEP**, STL | Yes | Cleaner API than cq-gridfinity; build123d also *not* in nixpkgs. |
| 8 | [tkubic/GridfinityShadowMaker](https://github.com/tkubic/GridfinityShadowMaker) | MIT | Python (PyQt5 + OpenCV + ezdxf) + OpenSCAD | **Yes** — photo + 3" token → threshold → DXF → SCAD shadow board | STL, 3MF template | Yes in principle (scripts), but PyQt5 GUI + Windows-centric paths | Reference implementation of *silhouette → DXF → pocket*. Older, GUI-first. |
| 9 | [tensornext/tooltrace-designer](https://github.com/tensornext/tooltrace-designer) | MIT | TypeScript (client-only) | **Yes** — photo → click-trace → foam or Gridfinity | DXF, SVG, STL, 3MF, JSON | Yes (static site) | Unproven (0 stars, Oct 2026). Read for approach only. |
| 10 | [ntindle/gridfinity-space-optimizer](https://github.com/ntindle/gridfinity-space-optimizer) | MIT | TypeScript | No outlines, but **foam sheet mode**: drawer outline + one pocket per placed bin, `foam/foam-insert.dxf` + `.svg` at true mm, 10–50 mm thickness steps | STL/3MF parts, DXF/SVG, JSON | Yes (static/Node) | The only thing found that emits a **drawer-scale foam sheet**. 15 stars, very active (pushed today). |

Also seen, not ranked: `vector76/gridfinity_openscad` (MIT, the ancestor of #3, 408 stars),
`PaulBone/gfthings` (build123d), `kmeisthax/gridfinity-cadquery` (no licence file →
NOASSERTION, avoid). Index of everything: <https://gridfinity.xyz/> (unofficial wiki; the site
and its repo declare **no licence** — cite it, don't copy from it).

### Verdicts
- **Build on #1 or #2, not #3.** #1 (MIT) for full bins with lips/magnets/scoops; #2
  (Apache-2.0) when the input is literally "one polygon, give me a pocket". Both are pure
  OpenSCAD, both work with `openscad -o`, neither drags in AGPL/GPL.
- **#4 Pocketry is the one to study or reuse.** It already does outline import from SVG, fit
  checks, 3MF multicolor, DXF/SVG export and has a Node CLI. Decide early whether you are
  comfortable with AGPL-3.0-only; if not, don't copy its code — copy the *feature list*.
- **No OSS project does STEP from a traced outline via OpenSCAD.** OpenSCAD cannot export STEP
  at all. STEP requires #6/#7 (CadQuery/build123d) or SolidCraft (#5). If STEP matters, it is
  a Python slice, and it cannot be built inside a pure nixpkgs closure today.
- Nothing here accepts a **drawer rectangle + N tool outlines + foam thickness** and emits a
  printable/cuttable foam panel *plus* a printable bin option. #10 does the grid-snapped
  version; #4/#8/#9 do single-tool versions.

---

## 2. nixpkgs status (channel `nixos-unstable`, checked via raw `pkgs/...` sources)

| Attribute | Version | Licence | Platforms | Notes |
|---|---|---|---|---|
| `openscad` | **2021.01** | gpl2 | unix | Qt5 build; `lib3mf` linked and a passthru test does `echo 'cube([1,1,1]);' \| openscad -o cube.3mf -` **inside the build sandbox** → STL/3MF export is proven display-free. CLI args: `-o`, `-D var=val`, `--camera`, `--imgsize`. No STEP export. |
| `openscad-unstable` | **2026.11-RC1-unstable** | gpl3Plus | unix | Same package, dev snapshot. **Use this one** — gridfinity-rebuilt and Gridfinity Extended both assume dev features (`textmetrics`, manifold backend). |
| `openscad-lsp` | present | — | — | Editor support only. |
| `python3Packages.cadquery` | **absent** | — | — | Not in `python-packages.nix`; no `pkgs/by-name/ca/cadquery`. |
| `python3Packages.build123d` | **absent** | — | — | Same — absent. |
| `prusa-slicer` | 2.9.8 | agpl3Plus | unix | CLI: `--export-gcode` / `-g`, `--export-3mf`, `-o`, `--load`, `--slice`-style actions, documented in man page; runs headless. |
| `orca-slicer` | 2.5.3 | agpl3Only | **linux** | Embeds python312; GUI-linked, CLI exists but less exercised headless. |
| `bambu-studio` | 02.08.00.50 | agpl3Plus **+ unfree** | linux | Marked unfree in nixpkgs (proprietary networking lib dlopen'd) → needs `allowUnfree`. Avoid in a flake for a hobbyist who may not want that flag. |
| `freecad` | 1.1.4 | — | — | Present; the fallback if you want STEP + Drawing/Path workbench. |

Useful Python bits that **are** in nixpkgs (all verifiable in `pkgs/top-level/python-packages.nix`):
`shapely`, `ezdxf`, `svgpathtools`, `trimesh`, `manifold3d`, `solidpython2`, `numpy-stl`.
That is exactly the set needed for an outline pipeline: parse SVG → `shapely` buffer for
fit allowance → `ezdxf` write DXF, no CadQuery required.

Not in nixpkgs: any Gridfinity package, any layout tool, Pocketry. There is also no
`gridfinity` flake on nixpkgs; a new flake would be packaging, not splitting an existing one.

**Practical nix notes**
- `openscad -o out.stl in.scad` needs no X. Only PNG (`--camera`/`--imgsize`) and preview are
  risky; set `QT_QPA_PLATFORM=offscreen` if a Qt plugin complains.
- 2021.01 will likely run kennetek's current main (grep of `gridfinity-rebuilt-bins.scad`,
  `src/core/bin.scad`, `src/core/cutouts.scad`, `src/core/standard.scad` found no `roof(` or
  `textmetrics`; type mixing like `concat(as_2d(grid_size), 1)` may warn), but it is 5 years
  behind and slow; pin `openscad-unstable`.
- None of these are unfree except `bambu-studio`. PrusaSlicer/OrcaSlicer/OpenSCAD are all
  AGPL/GPL — fine to *call* from a flake, fine to ship as a runtime dep.

---

## 3. Layout / planning tools (Gridfinity, drawer scale)

| Tool | Licence | Offline? | Data in/out | Verdict |
|---|---|---|---|---|
| [andymai/gridfinity-layout-tool](https://github.com/andymai/gridfinity-layout-tool) → gridfinitylayouttool.com | **AGPL-3.0** | Yes — PWA, or self-host the static nginx image `ghcr.io/andymai/gridfinity-layout-tool` | JSON layout with published schema (`/schema/layout.schema.json`, `version 1.0`, drawer/grid/layers/bins), zip archive of all layouts, STL/STEP/3MF per bin+fork, print list; settings can auto-save exports into a folder or POST them to a URL | **Don't rebuild this.** It is the layout layer, and the JSON schema is a de-facto interchange format worth matching. "Open source, not open contribution." |
| [ntindle/gridfinity-space-optimizer](https://github.com/ntindle/gridfinity-space-optimizer) | MIT | Yes (static) | Drawer dimensions in → bin plan; downloads zip incl. `foam_sheet` (DXF/SVG, 1:1 mm), `laser_cut`, JSON layout | The only layout tool with a **non-printed foam mode**; closest prior art for the shadowfoam slice. |
| gridmint.net | Proprietary, free (no repo, no OSS licence) | No | Photo→outline with local AI, 200+ inserts, SVG/DXF export, STL/STEP/3MF, Bambu project | Competitive proof the feature set is in demand; nothing to reuse. |
| gridfinity.xyz | none declared | — | link index only | Reference list, not a tool. |

Adjacent commercial: **Gridbox Pro** (desktop, Mac/Win) markets exactly "shadowboxes traced from a
photo" — i.e. the foam use case is currently a paid product, not an OSS one.

---

## 4. Shadowfoam / shadowbox: the actual method, and whether a polygon → cut path is possible

### The method (primary source: Shadow Foam's own guide + cutting-instructions PDF)
1. Lay tools out on the foam, **≥5 mm apart**, take a photo for reference.
2. Scalpel held **like a pencil, blade 90° (perpendicular) to the foam** — *not* 45°. Trace-cut
   lightly around the tool while holding it still.
3. Remove the tool, re-cut the same line down to the depth you want (blade length / visible
   foam layers act as the depth gauge); **leave ~10 mm at the bottom**.
4. **Peel out the stacked layers** by hand from a point rather than an edge. Foam is
   multi-layer laminate — depth is consumed in whole layers (30/50/70 mm products).

> The "45°" folk method belongs to router-cut Kaizen foam (bevel the wall so the top face is
> wider than the pocket). It is a finishing/undercut choice, not the standard Shadow Foam cut.
> If you want a 45° wall you must offset the top contour outward by depth·tan(45°) = depth —
> i.e. two contours (top = outline + d, bottom = outline), which is a genuine reason to
> generate the cut file in software rather than by hand.

### Existing generators for foam
- **None dedicated and OSS.** Shadow Maker (#8), tooltrace-designer (#9), Pocketry (#4),
  Gridmint (proprietary) all can emit an outline as SVG/DXF; space-optimizer (#10) emits a
  drawer-scale foam sheet DXF/SVG. FoamKerf (foamkerf.com) is a paid commercial studio
  ($12.90–$159) with MCP server — commercial, not reusable.
- **Traced polygon → cut path is a direct conversion**, no CAD needed: the polygon *is* the
  cut path. What makes it print/CNC-ready is three offsets, not geometry translation:
  - *fit clearance*: buffer outline outward 0.3–0.5 mm (per tool, per printer) — `shapely`
    `buffer(+0.4)`, or Pocketry's per-edge allowance;
  - *tool radius*: a router bit of Ø6 mm cannot enter a corner sharper than r3 — either
    accept over-cut (dogbone) or pre-round the polygon; a laser/drag-knife/kiss-cut needs no
    radius compensation but does need *kerf* (laser ≈ 0.1–0.2 mm, cut twice or measure with a
    test coupon);
  - *top-wider-than-bottom*: for a 45° wall, emit two contours (top offset = depth) and cut as
    a ruled surface; or just emit the wider contour and let the hand-cut be vertical.
- Output formats that all slicers/laser/CNC front-ends accept: **DXF (R12 or 2000)** and
  **SVG in mm units at 1:1**. `ezdxf` (in nixpkgs) writes the former; for laser/CNC you
  usually want one closed polyline per pocket, on a single layer, y-up, and a separate layer
  for the panel outline.

### Verdict for the foam slice
This is the **cheapest credible thing to build yourself**, because the hard part (photo →
clean closed outline) is already in Tracefinity, and the output is 2D: no mesh, no slicer, no
OpenSCAD needed for the foam path. A pipeline of
`Tracefinity SVG → shapely offset/clean → ezdxf/SVG 1:1 sheet with panel outline + labels`
is a few hundred lines of Python, runs headless, and uses only nixpkgs packages. Adding the
matching 3D pocket (wromijn block or kennetek `cut_move`) is the same polygon extruded.

---

## 5. Recommended first slice (for a new Nix flake)

1. **`outline2foam`** (2D, pure Python, nixpkgs-only): input = one or more closed SVG outlines
   (from Tracefinity) + sheet W×H + thickness + clearance → output = 1:1 SVG and DXF with a
   panel outline layer, one closed pocket per tool, optional 2-contour bevel, optional text
   labels. Validate with `ezdxf` + a `pytest` round-trip (read the DXF back, assert area and
   bbox in mm).
2. **`outline2bin`** (3D): reuse `wromijn/openscad-gridfinity-block` (Apache-2.0) or
   `kennetek/gridfinity-rebuilt-openscad` (MIT, `cut_move`) via `openscad-unstable -o bin.stl`,
   driving parameters through `-D`. Ship the .scad as a flake input, not vendored, so licence
   stays with upstream.
3. **Explicitly not now**: STEP export (needs CadQuery outside nixpkgs), STEP/3MF bin
   libraries (#6/#7), layout planning (use `gridfinitylayouttool.com` and read its JSON
   schema), photo tracing (Tracefinity already does it, better than a weekend rewrite).

Reuse over build: OpenSCAD bin engine, layout tool, tracer. Build only the glue nobody has:
**outline → drawer-scale sheet, with clearance and bevel handled honestly**.

---

## Sources

- <https://github.com/kennetek/gridfinity-rebuilt-openscad> — MIT; README "Recommendations" (dev snapshot), `tests/openscad_runner.py`, `docs/bins.md` (`cut_move`)
- <https://github.com/wromijn/openscad-gridfinity-block> — Apache-2.0; README (block-subtract API)
- <https://github.com/ostat/gridfinity_extended_openscad> — GPL-3.0; README (dev version, manifold, textmetrics); `gridfinity_item_holder.scad` (parametric shapes only)
- <https://github.com/wcscr/pocketry> — AGPL-3.0-only; README (SVG/DXF export, `npm run export:bin`, Node 26), docs/README.md
- <https://github.com/tharje/gridfinity-solidcraft> — MIT; README (solid-for-cutouts bins, `gen/gridfinity.py`, script entry with approval hash)
- <https://github.com/michaelgale/cq-gridfinity> — MIT; README (boxes with custom cutouts, STEP)
- <https://github.com/Ruudjhuu/gridfinity_build123d> — MIT; README
- <https://github.com/tkubic/GridfinityShadowMaker> — MIT; README (photo → DXF → SCAD, token scale)
- <https://github.com/tensornext/tooltrace-designer> — MIT; README
- <https://github.com/ntindle/gridfinity-space-optimizer> — MIT; README + docs/feature-map.md F13 (foam sheet DXF/SVG)
- <https://github.com/andymai/gridfinity-layout-tool> — AGPL-3.0; README, docs/schemas/layout.md, docs/self-hosting.md
- <https://gridfinity.xyz/> — unofficial wiki, no licence declared
- <https://gridmint.net/en/> — proprietary free web tool
- <https://shadowfoam.com/blogs/article/a-guide-to-shadowfoaming> — official cutting guide (90° scalpel, peel layers)
- <https://cdn.shopify.com/s/files/1/0776/0894/3956/files/Cutting_Instructions.pdf> — official cutting PDF (≥5 mm spacing, photograph layout, peel from a point)
- <https://www.youtube.com/watch?v=xslMoZvp2Uw> — 45° bevel used by hand as an alternative technique
- <https://gridfinitylayouttool.com/docs/reference/layout-file>
- nixpkgs (nixos-unstable): `pkgs/by-name/op/openscad/package.nix`, `pkgs/by-name/op/openscad-unstable/package.nix`, `pkgs/by-name/pr/prusa-slicer/package.nix`, `pkgs/by-name/or/orca-slicer/package.nix`, `pkgs/by-name/ba/bambu-studio/package.nix`, `pkgs/by-name/fr/freecad/package.nix`, `pkgs/top-level/python-packages.nix` (ezdxf, shapely, trimesh, manifold3d, solidpython2, svgpathtools, numpy-stl)
- <https://github.com/tracefinity/tracefinity> — MIT; README (STL/3MF + SVG, Docker, IS-Net, 2 GB RAM)
- <https://manpages.debian.org/testing/prusa-slicer/prusa-gcodeviewer.1.en.html> — `--export-gcode`, `-o`

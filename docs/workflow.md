# Workflow: from a tool in the hand to a pocket in a drawer

The procedure the pipeline is built around. Every measurement has a second, independent check,
because a traced outline is only as good as its scale and a cut foam panel is irreversible.

## 1. Capture (phone on a fixed mount)

- Rig: phone clamped above the bench at a fixed height, fixed lens, fixed white balance and
  light; a sheet of A4, Letter, A3 or Tabloid paper as the calibration plane. Tools may
  overhang the paper; the tracer handles it.
- One station for every photo: same distance, same lighting, same paper corner marks visible in
  frame. A photo station saved in Tracefinity records the setup.
- Complex or tall objects (drill bodies, power tools, anything with an undercut) are a photo
  set for RealityScan, not a single top-down frame.

## 2. Measure (digital caliper) and calibrate

- The caliper is the ground truth. For each tool record two overall dimensions (length,
  width) and, where the pocket needs it, the height. These go in the tool's notes and are used
  to check the traced polygon's bounding box.
- Scale comes from the paper corners (or a scale bar in a photogrammetry scene). After tracing,
  compare the polygon's bounding box against the caliper numbers; a mismatch above ~1 % means
  the calibration or the photo orientation is wrong — redo, do not scale by eye.
- Shadowfoam needs the tool's depth as well as its outline: measure thickness of the tool where
  it sits in the foam, plus the foam sheet thickness. Leave ~10 mm of foam as the base.

## 3. Trace (Tracefinity, local models)

- Upload the photo, adjust the paper corners, trace with `isnet` (fast, ~0.8 s) and switch to
  `birefnet-lite` (~3.6 s) for shiny or reflective metal where the first mask is ragged.
- Save only outlines that pass the caliper check. The tool library is the asset: a tool saved
  once is reused in every drawer.
- Group tools into a project per drawer or per category.

## 4. Produce

| Target | Producer | Output | Notes |
| --- | --- | --- | --- |
| Gridfinity bin | Tracefinity (or `outline2bin`, M3) | STL / 3MF | 42 mm grid, magnet holes, stacking lip; cutout clearance and chamfer are bin settings |
| Foam cut sheet | `outline2foam` (M2) | 1:1 DXF + SVG | `panel` layer = drawer inside size; `pocket` layer = one closed contour per tool with fit clearance (start 0.4 mm); ≥ 5 mm web between pockets |
| Drawer layout | `layout` (M4) | JSON + sheet | grid cells for bins, remaining area as foam panel |
| Shadowbox / enclosure | SolidCraft (Windows GUI or headless CLI) | STL / 3MF / STEP | parametric: drawer W×D×H, wall, foam depth as named parameters |
| Gridfinity tray with pockets | `outline2tray` (M8) | STL / STEP / `.sc` | Gridfinity plugin bin (solid, lip) with each outline buffered and cut `--tool-depth` into the top |
| Shadow foam from a tray | `tray2foam` (M9) | 1:1 DXF + SVG + manifest | the same tray as a foam block: panel = bin outer footprint, pockets at the tray positions; `--foam` > pocket depth, base ≥ 10 mm noted |

## 5. Cut and print

- **Shadowfoam (official method):** print the 1:1 sheet, place it on the foam, hold a scalpel
  like a pencil at 90° to the foam and trace the contour; remove the tool, re-cut to depth
  following the same line, keep the base, then peel the laminate layers of each pocket from a
  point. The 45° bevel is a router cut (Kaizen style), not the hand method — use the optional
  inset contour only for a router.
- **Gridfinity:** slice the bin STL/3MF in the installed slicer; print baseplates for the
  drawer, fill cells with bins.
- **Verification after cutting:** try the tool in the pocket before peeling the last layer; a
  tight pocket is fixed by peeling one more layer, a loose one is not fixable — that is why
  clearance starts small and the calibration is checked first.

## 6. Complex objects (RealityScan, Windows)

- Photo set around the object with a scale bar (or two marked points measured with the
  caliper) in frame.
- RealityScan 2.2 with GPU on Windows: align, mesh, texture optional; export OBJ/GLB/STL.
- The mesh is a reference solid, not a machined part: expect holes and non-watertight edges.
  Import into SolidCraft as a mesh body to model the pocket or enclosure around it; the
  caliper dimensions remain the dimensioning reference.

## Data locations

| What | Where |
| --- | --- |
| Tracefinity state (tool library, photos, exports) | `--data-dir` (default `${XDG_DATA_HOME:-~/.local/share}/sporvaerk`) |
| Shared folder between Windows and the guest | `~/tools-data` (WSL) = `\\wsl.localhost\NixOS\home\nixolotl\tools-data` (Windows) |
| Drawer layouts and cut sheets | `$DATA/drawers/<drawer-name>/` |
| Scan photo sets and meshes | `$DATA/scans/<name>/photos`, `$DATA/scans/<name>/mesh` |

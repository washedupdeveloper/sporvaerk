# RealityScan scan handoff: folder contract, mesh-check and the Windows batch

## Why

M7a: complex tools are scanned by RealityScan on the Windows host (the guest has no supported
GPU path for it, D7) and everything after reconstruction runs in the guest. The boundary is a
folder: photos in, mesh out, the scale recorded; plus a guest-side `mesh-check` that measures an
exported mesh without trusting it, and a Windows batch that drives RealityScan headless.

## What Changes

- Folder contract: `~/tools-data/scans/<name>/` with `photos/` in, `mesh/` out and `meta.json`
  carrying `scale.kind` (`typed_distance` | `scale_bar`) and a positive `scale.mm`.
- `packages.mesh-check` / `apps.mesh-check` (trimesh): a mesh file or a scan directory; prints
  vertex/triangle count, watertightness, `bbox_mm` (metres by default, `--unit mm` otherwise)
  and for a scan directory the scale record; `--json` for one JSON object; exit 0/2. A scan
  directory without `meta.json` or a valid scale is refused.
- `scripts/realityscan-export.cmd` and `scripts/realityscan-export.obj.xml`: the Windows batch
  runs `RealityScan.exe -headless -set appQuitOnError=true -newScene -addFolder photos -align
  -selectMaximalComponent -setReconstructionRegionAuto -calculateNormalModel -exportModel
  "Model 1" mesh\model.obj [params xml] -save scan.rsproj -quit`; it resolves the exe from
  `REALITYSCAN_EXE` or the Epic install folders and never passes `-silent`/`-stdConsole`
  (measured: both abort RealityScan 2.2.0.119430 with 0x80070057 before any command runs).
- `docs/usage-realityscan.md` documents the contract, the measured CLI behaviour and the
  mesh-check output; `DECISIONS.md` D15 and `MILESTONES.md` M7a record it; `checks.unit-meshcheck`
  runs the scenarios and `checks.unit-realityscan-cmd` reads the batch's flags.

## Out of scope

- Remeshing / hole closing (Blender) and importing the mesh into SolidCraft: later work.
- Any GPU path in the guest (D6/D7).
- Accepted blocker: the "one real scan exported" acceptance needs a photo set RealityScan can
  align. The five catalogue product shots tried (Bahco 4130/4131) align to no component.

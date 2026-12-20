# RealityScan scan handoff (Windows → guest)

Complex tools are scanned by RealityScan on the Windows host (the guest has no supported GPU
path for it). This flake owns the boundary: the folder contract, the Windows batch that drives
the headless CLI, and the guest-side `mesh-check`.

## Folder contract

Scans live under `~/tools-data/scans/<name>/` in WSL — from Windows
`\\wsl.localhost\NixOS\home\nixolotl\tools-data\scans\<name>`:

```
scans/<name>/
  photos/     input images (JPEG/PNG); -addFolder reads this directory
  mesh/       exported mesh (mesh-check reads the single mesh here unless meta.json names "mesh")
  meta.json   {"name": ..., "scale": {"kind": "typed_distance" | "scale_bar", "mm": 120, ...}}
  scan.rsproj RealityScan project written by the batch
  scan.rsproj.cache/  RealityScan's cache, if kept
```

`meta.json` records the scale. `kind` is `typed_distance` (Define Distance, F4: two control
points joined and the measured distance entered in metres — the model then carries real-world
scale and exports in metres) or `scale_bar` (markers/distance definitions file). `mm` is that
known length in millimetres; an optional `note` says what was measured. `mesh` is optional and
names the mesh file relative to the scan folder when `mesh/` holds more than one.

## Scan on Windows

RealityScan is happier on local Windows storage than on a WSL path: its GUI could not open the
tools-data project from `\\wsl.localhost\...` (owner report), even though headless `-addFolder`
does read the UNC path (`Added 5 images.` in `%TEMP%\RealityScan.log`). So the batch stages a
UNC scan folder to `%LOCALAPPDATA%\sporvaerk\scans\<name>`, runs there, copies `mesh\` and
`scan.rsproj` back into the scan folder and removes the staging copy. A drive path (`C:\...`)
runs in place — useful when working in the RealityScan GUI.

Sign in to RealityScan once in the GUI under the Windows user that runs the batch; headless
runs reuse that login (the login dialog itself is not headless). Then, from `cmd` or PowerShell,
run the batch from this repository (it resolves `RealityScan.exe` from `REALITYSCAN_EXE` or the
standard Epic Games install folders):

```
scripts\realityscan-export.cmd \\wsl.localhost\NixOS\home\nixolotl\tools-data\scans\bahco-4130
```

Inside the work folder (the staging copy, or the scan folder itself for a drive path) it runs:

```
RealityScan.exe -headless -set appQuitOnError=true -newScene
  -addFolder <work>\photos -align -selectMaximalComponent -setReconstructionRegionAuto
  -calculateNormalModel -exportModel "Model 1" <work>\mesh\model.obj
  scripts\realityscan-export.obj.xml -save <work>\scan.rsproj -quit
```

`realityscan-export.obj.xml` is the OBJ/ASCII `ModelExport` profile (vertices and triangles, no
texture) passed as the optional `-exportModel` params XML. The GUI export dialog can produce the
matching file for this install: tick **Export an info file**, export once, then copy the
`ModelExport` tag out of the `.rsInfo` sidecar into an `.xml` (the app accepts that file on
`-exportModel`). If the params file is absent the batch calls `-exportModel` without it and
RealityScan uses the current export settings.

Measured on RealityScan 2.2.0.119430 (this host):

- `-silent` and `-stdConsole` are **not accepted**: the process exits immediately with
  `0x80070057` (E_INVALIDARG) before running any command. Do not pass them.
- `-headless`, `-newScene`, `-addFolder` (a `\\wsl.localhost\...` UNC path is read: log line
  `Added 5 images.`), `-align`, `-selectMaximalComponent`, `-setReconstructionRegionAuto`,
  `-calculateNormalModel`, `-save` and `-quit` execute in order.
- A failed command does not end the process (the app stays open and the run hangs); pass
  `-set appQuitOnError=true` and be ready to end the process.
- Alignment needs overlapping photos. Five catalogue product shots of the Bahco 4130/4131
  (studio angles on white) detect 1462–7357 features each and reconstruct in 0.29 s, then no
  component exists, `setReconstructionRegionAuto` has nothing to bound and
  `calculateNormalModel` fails with `0x5051` — "You need to select a component". A real scan
  wants 30–60 overlapping photos around the tool (turntable) plus the scale reference.
- The batch's staging path was exercised with a stub `REALITYSCAN_EXE`: a `\\wsl.localhost\...`
  scan folder was copied to `%LOCALAPPDATA%\sporvaerk\scans\<name>`, the stub's
  `mesh\model.obj` and `scan.rsproj` appeared back in the scan folder, the staging folder was
  removed, and a `C:\` scan folder ran in place with no staging folder.

## Check the mesh in the guest

```sh
nix run .#mesh-check -- ~/tools-data/scans/bahco-4130
nix run .#mesh-check -- ~/tools-data/scans/bahco-4130/mesh/model.obj
nix run .#mesh-check -- --json ~/tools-data/scans/bahco-4130
```

The first form reads `meta.json` (and refuses a scan folder that has no valid scale record); a
mesh file prints the same measurements without a scale line. `--unit m` (default) reads mesh
coordinates as metres — RealityScan's unit after a distance entered in metres; `--unit mm` reads
millimetres directly. Output:

```
mesh: /home/nixolotl/tools-data/scans/bahco-4130/mesh/model.obj
vertices: 54832
triangles: 109660
watertight: no
bbox_mm: 120.30 x 42.10 x 15.80
scale: typed_distance 120 mm - overall length, Bahco 4130/4131 spec sheet
```

`--json` prints one JSON object with `mesh`, `vertices`, `triangles`, `watertight`, `bbox_mm`
(three numbers) and, for a scan directory, `scale`. Exit codes: 0 ok, 2 bad usage or input or a
missing scale record.

RealityScan meshes are not watertight by default (holes where no camera saw the surface); the
measurement says so rather than pretending. Cleanup/remesh is later work.

## Workflow

1. Photograph the tool: 30–60 overlapping photos around it, plus a scale bar or a caliper
   measurement of a known length.
2. Put the photos in `~/tools-data/scans/<name>/photos/` and write `meta.json` with the scale
   record (e.g. `{"scale": {"kind": "typed_distance", "mm": 120, "note": "overall length"}}`).
3. Run `scripts\realityscan-export.cmd \\wsl.localhost\NixOS\home\nixolotl\tools-data\scans\<name>`
   on Windows: staged to a local copy, align, normal-detail model, export to `mesh\model.obj`,
   copied back.
4. `nix run .#mesh-check -- ~/tools-data/scans/<name>`: read the dimensions, watertightness and
   triangle count.

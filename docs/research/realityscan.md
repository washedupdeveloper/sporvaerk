# RealityScan for a Windows 11 + WSL2 NixOS hobbyist scan→CAD pipeline

Research date: 19 December 2026. Host target: Windows 11 + WSL2 NixOS, AMD Radeon RX 9070 XT (RDNA4, gfx1201, 16 GB VRAM, no CUDA).
Confidence labels: **[V]** = stated by Epic primary source (realityscan.com / dev.epicgames.com docs / Epic KB); **[S]** = credible secondary (press, wiki, forum staff); **[U]** = not verified / inference.

---

## 1. Product line in 2026

- **RealityScan desktop is the renamed RealityCapture.** The rebrand happened at 2.0 (17 June 2025); the old mobile "RealityScan" became "RealityScan Mobile" **[V]** (realityscan.com/news, 2025-06-17).
- **Current desktop version: 2.2, released 24 June 2026.** Release-note index top entry is 2.2; 2.1 (20 Nov 2025), 2.1.1 (maintenance, Mar 2026). News feed has no newer release through 9 Dec 2026, so 2.2 is the latest as of this writing **[V]** (dev.epicgames.com/documentation/realityscan/release-notes; realityscan.com/news). Build strings seen in the wild: 2.2.0.119039 / 2.2.0.119430 / 2.2.0.53894 **[S]** (docs/docker page, forum posts).
- **Separate app, not part of Unreal Engine.** It installs through the **Epic Games Launcher → Unreal Engine (left nav) → RealityScan tab**, as its own program (`C:\Program Files\Epic Games\RealityScan\RealityScan.exe`, projects `.rsproj`) **[V]** (Getting RealityScan docs; Headless Mode docs). You do not need to install Unreal Engine itself, but you do need the Launcher + an Epic Games account.
- **Platforms:**
  - **Windows**: primary platform; 64-bit Win 8/8.1/10/11 or Windows Server 2008+ per download page; KB page says Win 10/11/Server 2016+ (docs are internally inconsistent on the oldest supported Windows) **[V]**.
  - **Linux**: separate **"RealityScan for Linux (Wine)" 2.1** — a CLI-focused build packaged in a bundled CodeWeavers Wine prefix (`.deb` / `.rpm`, installs to `/opt/realityscan`). Epic calls it **experimental**; the GUI can start but is explicitly not recommended (graphics glitches, focus issues); supported path is **CLI only** (locally or via REST/gRPC Remote Command Plugin). Requires an **NVIDIA GPU, ≥8 GB VRAM, 16 GB RAM**, Ubuntu 24.04 (kernel 6.14) or Fedora 39 (kernel 6.10) **[V]** (RealityScan for Linux docs; Installation (Linux) docs; Docker Deployment docs).
  - **macOS: none** **[V]** (no macOS download, no macOS docs).
  - **RealityScan Mobile 1.9** (iOS/Android, released 26 Aug 2026) is a separate free phone app that can capture *and process* on-device **[V]**.
- Legacy: capturingreality.com and its account portal closed 9 Dec 2026; RealityCapture 1.4/1.5 perpetual holders can still request installers; the legacy licensing server/PPI system was retired in Aug 2026 **[V]**.

---

## 2. Hardware requirements — does it need CUDA on this AMD card?

**Short answer: no CUDA needed on Windows since 2.2; the RX 9070 XT is on the supported list. Linux/WSL is still NVIDIA-only.**

- The **official requirements pages are stale**: they still list "CUDA Compute Capability 3.5+ (6.1 recommended)", 8 GB RAM, 1 GB VRAM, AVX2 CPU, 4 cores/16 GB RAM recommended, and the download page still says NVIDIA for Windows **[V]** (hardware-and-software-requirements; KB DB58; download page).
- **RealityScan 2.2 release notes (24 June 2026) override that for Windows**: "full AMD GPU support… every reconstruction stage that's accelerated on GeForce and Quadro is now equally accelerated on Radeon and Radeon PRO — same pipeline, same speed". Explicit list includes **RDNA 4 (gfx1201): Radeon RX 9070 XT / 9070 / 9070 GRE, Radeon AI PRO R9700** and RDNA 4 (gfx1200) RX 9060 XT/9060; also RDNA 3/3.5 and Ryzen AI Max "Strix Halo". AMD and NVIDIA cards can be **mixed in one machine** and used in parallel. Marked **"Available on Windows. Linux coming later."** **[V]** (RealityScan 2.2 docs; realityscan.com/news/realityscan-2-2-is-here-with-full-amd-gpu-support-download-today).
- **Minimums (documented)**: 8 GB system RAM, 1 GB VRAM, 64-bit CPU with AVX2 (SSE4.2 also mentioned), 4 cores + 16 GB RAM recommended. Meshing/coloring/texturing are out-of-core, so 16 GB RAM is stated as enough even for very large datasets (component workflow) **[V]**. Linux build minimum: 16 GB RAM, NVIDIA 8 GB VRAM **[V]**.
- **API used on AMD**: not documented by Epic. A forum crash report shows the faulting module is `amdhip64_7.dll` (AMD HIP runtime) inside `RealityScan_MvsDepthMapsV02_Hip` — i.e. the AMD path is a HIP build of the depth-map kernels **[S]** (forums.unrealengine.com/t/…rx7800-xt…/2818690). Wine on Linux requires Vulkan for GPU **[S]** (Docker Deployment docs).
- **What actually happens on an RX 9070 XT (Dec 2026)**:
  - It is a listed, supported card on Windows **[V]**.
  - Early 2.2 was rough: users reported **"GPU Error 98"** on image alignment (RX 9070 XT and RX 7800 XT) and crashes in `amdhip64_7.dll` during Normal/High Detail mesh. Workarounds: **turn off GPU acceleration for alignment** (Alignment → Advanced), or **downgrade Adrenalin to 26.6.4**. Epic staff supplied a replacement `amdhip64_7.dll`. Later posts report it **working on Adrenalin 26.10.1 and 26.11.2** ("fixed for me") **[S]** (forums: GPU Error 98 thread; RX 7600 XT thread; crash thread).
  - No official minimum AMD driver version is published **[U]**. Practical advice: use a recent Adrenalin (≥26.11.x reported good); if alignment throws GPU Error 98, disable GPU acceleration for alignment only; if meshing crashes in `amdhip64_7.dll`, try 26.6.4.
  - No official benchmark of the 9070 XT exists; Epic claims speed parity with the CUDA path **[V]** (claim), real numbers **[U]**.
- **If no compatible GPU is detected**: app still installs and runs, can do **image registration only** — "you won't be able to create models or textures" **[V]**. Forum reports show the legacy-style message "could not find a usable NVIDIA graphics card…" appearing on AMD when the driver/HIP path fails **[S]**.
- **Linux/WSL**: RealityScan for Linux requires an NVIDIA GPU (8 GB VRAM) **[V]**. AMD on Linux is "coming later" **[V]**. So the RX 9070 XT gets **no GPU acceleration in WSL/NixOS** today; a NixOS VM won't even see the dGPU without passthrough, and even with passthrough the build is NVIDIA-only **[U]** (inference from requirements).

---

## 3. Licensing, pricing, account, offline

- **Free tier**: individuals and small businesses with **< $1,000,000 USD revenue in the past 12 months**, plus students, educators/schools (no revenue limit) and government non-commercial use. Includes **all RealityScan features** — no feature gating between free and paid **[V]** (realityscan.com/license; /download; news 2026-12-09).
- **Paid tier** (above $1M): **$1,250 USD excl. VAT per seat per year**, managed in the Epic Developer Portal; 30-day free trial; custom terms >25 seats **[V]** (news 2026-12-09). The license page rendered **£1,140/seat/year** in this session — that is a geo-localised display of the same seat price **[S/U]**.
- **Account/EULA**: Epic Games account + Epic Games Launcher required to install; during install you must accept the RealityScan Pricing options and the **EULA** **[V]** (Getting RealityScan docs; getting-realityscan).
- **EULA key points** **[V]** (realityscan.com/eula):
  - §6: **you own what you produce** — Epic claims no rights in content you generate or import.
  - §1: **Sample Datasets are licensed for non-commercial use only** (relevant if you download Epic's sample sets for testing a commercial workflow).
  - §2: seats are per **User**, not per machine; one user may use it on multiple computers; a **non-commercial exception** waives the seat requirement for non-commercial use.
  - §4: Epic may update the app remotely; §16: audit rights for seat compliance (commercial).
  - Governing law New York; users in Russia/Belarus ineligible.
- **CLI/headless/Linux licensing**: no separate terms. The free tier covers "all RealityScan features"; the license pages and EULA do not carve out CLI, headless, servers, or Linux. Seat is per user **[V]** for the license text; the "no carve-out" reading is **[S]** (aerocartwright analysis, consistent with the text).
- **Offline**:
  - **No offline installer on the free tier.** The standalone/offline installer is only downloadable from the Epic Developer Portal with a **valid paid seat or Unreal subscription**; Epic forum staff confirm this ("the offline installer is only available for download through the Dev Portal with a valid subscription") **[V/S]** (license FAQ accordion; forum thread 2596789; forum thread 2668893: "to install it you need internet access, then to run it you don't").
  - **Runtime**: after install, processing is documented as local (out-of-core on your disks); no per-render online check is described. Epic's forum answer: internet needed to install, not to run **[S]**.
  - **Headless/CLI caveat**: the Headless Mode docs warn that "certain dialogs (e.g., the login window) will still require user interaction" **[V]**. Community automation projects report you must **launch the GUI once and sign in under the same Windows user**; headless runs then reuse the cached login **[S]** (MCP-RealityScan README; fkrn75/realityscan-mcp).
  - A CLI flag **`-disableOnlineCommunication`** exists ("Disable any online communication") **[V]** (All Commands / Configuration Commands docs).

---

## 4. Exports, mesh quality for CAD, scale calibration

### Export formats (desktop model export)
From the official Model Export help page **[V]**:
- **Wavefront .obj**, **.ply** (binary or ASCII), **.fbx** (FBX 2011–2020, binary/ASCII), **.glb** (binary glTF), **.stl**, **.3mf**, **.usd / .usdz**, **.abc** (Alembic), **.dae** (Collada), **.dxf**, **.xyz**, **.ptx**, **.las**, **.partList**, plus textures-only.
- **No STEP / IGES / Parasolid / native CAD B-rep export.** Everything is a triangle mesh (or point cloud). **[V]** for the export list; the absence of CAD formats is **[V]** by enumeration.
- Point clouds: LAS (ASPRS classes), PTX, XYZ; registrations/cameras can be exported as **COLMAP**, **OpenCV**, **Bundler**, **XMP**, image lists (2.0/2.1) — useful for round-tripping into open-source pipelines **[V]** (2.1 release notes).
- Import: JPG/PNG/TIFF/EXR/WEBP/HEIC/BMP/RAW via Windows Imaging Component codecs (HEIC/RAW need the Microsoft HEIF/Raw extensions), plus video, LiDAR (PTX, E57, PLY, LAS, LAZ, ZFS, PTS), COLMAP/Bundler scenes **[V/S]** (KB yzP1; 2.1 notes).

### Is the mesh watertight / CAD-ready?
- **Not watertight by default on desktop.** The desktop docs document **Close Holes** (fills surface-bound holes, optional "Max edges count"), **Check Topology** (counts holes), **Remove Spikes**, **Smooth**, **Simplify**, selection/Filter tools **[V]** (Close Holes help; release notes). There is no documented "watertight" toggle for desktop 2.2 (unlike **RealityScan Mobile 1.9**, which now makes **Object-mode meshes watertight by default** and Standard-mode non-watertight **[V]**).
- Realistic expectation for a **complex tool** (wrenches, calipers, sockets with through-holes): the result is a dense, textured, possibly non-manifold triangle mesh with holes where the camera never saw. Practical pipeline: decimate in RealityScan → **Blender voxel remesh** (guaranteed watertight/manifold, then decimate) → STL/3MF; or bring the mesh into Fusion 360 / SolidWorks as a **mesh/graphics body** and convert to B-rep only for simple prismatic shapes. For Gridfinity/shadowfoam work you mostly need an *envelope* (bounding silhouette, depth, tool radius), not a B-rep, so a cleaned mesh plus calipers is usually faster than reverse-engineering solids. Blender-remesh route is standard practice **[S]** (blog.zolty.systems 2026-07-07; magiscan 2026 guide).
- **No parametric/CAD history** is produced. Converting a mesh to a solid for a complex tool is often worse than re-modeling from measurements **[U]** (general practice).

### Scale / reference calibration (built in)
- **Define Distance** tool (F4) in 3D/2D views: place **two control points**, drag a distance constraint, type the measured metres in **Defined distance**, then **Update/Align** to rescale. Endpoints must be visible in ≥2 images; add several constraints for accuracy **[V]** (Scaling a Scene help; Scale the Alignment tutorial).
- **Scale bars / coded targets**: RealityScan detects markers and auto-creates control points; a plain-text **Distance Definitions file** (`rap.txt`) maps marker pairs to known lengths so scale is applied automatically — good for a repeatable hobby rig **[V]** (Create a Distance Definitions File tutorial; Scale the Alignment).
- **GCPs / control points** with survey or measured coordinates; importable measurements/CSV; `defineDistance`, `importControlPointsMeasurements` CLI commands **[V]**.
- Default output units: enter distances in metres; the model then carries real-world scale. Photogrammetry has no intrinsic scale — always include a scale bar or known dimension in the photos **[V]**.
- Also relevant: **Reconstruction region** (set manually or auto), .rsbox export/import for re-use; **alignment/registration export** to COLMAP for downstream tools **[V]**.

---

## 5. CLI / automation / headless (Windows)

- **Yes — RealityScan keeps RealityCapture's CLI.** Flags are passed to `RealityScan.exe` and executed in order, exactly like GUI steps. Works from `cmd`, PowerShell, `.bat`, and `.rscmd` command files (`-execRSCMD`, drag-and-drop) **[V]** (Command Line Interface help; All Commands; RSCMD Command File docs).
  - Example (Epic's own pattern): `"C:\Program Files\Epic Games\RealityScan\RealityScan.exe" -newScene -addFolder X:\images -align -selectMaximalComponent -setReconstructionRegionAuto -calculateNormalModel -calculateTexture -save X:\job.rsproj -exportModel "Model 1" X:\out.obj X:\export.xml -quit` **[V/S]** (docs examples, Linux page example).
  - **`-headless`** hides the UI to a system-tray icon; **`-silent`**, **`-stdConsole`**, **`-writeProgress file`**, **`-set appQuitOnError=true`**, **`-set appIncSubdirs=true`**, **`-delegateTo`**, **`-execRSCMD`**, **`-disableOnlineCommunication`** exist **[V]** (Headless Mode; All Commands).
  - `-exportModel` needs **model name + path + params.xml** (export-parameter XML generated from the GUI export dialog) — plan for a saved XML template per format **[V]**.
- **Remote Command Plugin (2.1+)**: turns RealityScan into a REST and/or gRPC server; Python ≥3.10 clients included (`REST_client.py`, `gRPC_client.py`, `shell_client.py`, `test_cli_server.py`, logger servers); fleet control, pause/resume/abort, progress events, passive notification mode; `.rsplugin` + `.dll` ship with the install. Limitation: plain HTTP, **no TLS** **[V]** (Remote Command Plugin; Prerequisites and Limitations; Samples docs).
- **Login handling**: as above — first run must be an interactive GUI sign-in under that Windows user; headless inherits it. A modal dialog can still steal focus, so wrap with `-silent` and a watchdog **[V/S]** (Headless docs; MCP-RealityScan README).
- **Linux/WSL**: only the Wine-wrapped CLI (`realityscan-cli "<...>/RealityScan.exe" -newScene -addFolder "Z:\mnt\c\..." ...`), plus Docker container with GPU passthrough and REST/gRPC; **NVIDIA only** **[V]** (Installation (Linux); Docker Deployment).
- Community wrappers exist (MCP servers driving the CLI headlessly), which is a good sign the CLI is usable unattended on Windows **[S]** (ivarstudios/MCP-RealityScan; fkrn75/realityscan-mcp).

---

## 6. Verdict for this exact setup

1. **Run RealityScan on the Windows host, not in WSL.** Desktop 2.2 + Adrenalin ≥26.11 (or 26.6.4 if you hit the HIP crash) accelerates an RX 9070 XT on Windows; the Linux build is NVIDIA-only and Wine-bound **[V]**.
2. **Do not try to pass the GPU into NixOS/WSL for RealityScan** — Epic's Linux build requires NVIDIA 8 GB VRAM and AMD support is "coming later" **[V]**. Use WSL/NixOS for everything *after* reconstruction (Blender, OpenSCAD, Python, print pipeline), over `/mnt/c/...` or a shared folder.
3. **Install path**: Epic Games Launcher → Unreal Engine → RealityScan tab → accept EULA → install. Sign in once (e.g. “Remember me”). Launcher can be installed on Windows without any game purchases.
4. **Automation**: Windows `.bat`/`.ps1` + `-headless -silent -stdConsole` + `.rscmd`, or REST/gRPC if you want a queue. Expect to create one `export.xml` per output format from the GUI.
5. **Practical scan rig**: matte tool, cross-polarised or diffused light (shiny chrome is the main failure mode), turntable + a **printed scale bar / coded targets** for automatic scale, masking for busy backgrounds, component workflow for RAM hygiene; expect to close holes and voxel-remesh in Blender before CAD/Gridfinity work.
6. **Fallback if 2.2 AMD is unstable on a given driver**: downgrade/upgrade Adrenalin (26.6.4 ↔ 26.11.2), disable GPU acceleration for alignment, or use **RealityScan Mobile 1.9** (on-device, watertight Object mode) for smaller tools. Free tier is fine for hobby use under $1M revenue.

---

## 7. Open-source alternatives on AMD + ROCm/Linux (same job)

| Tool | Role | AMD/ROCm status | Note |
|---|---|---|---|
| **COLMAP 4.2.0** (Aug/Sep 2026) | SfM + MVS | **HIP/ROCm build** (`-DHIP_ENABLED=ON -DCMAKE_HIP_ARCHITECTURES=gfx1201`, CUDA and HIP mutually exclusive) accelerates PatchMatch dense stereo; GPU SIFT HIP merged on main Oct 2026 (post-4.2.1, source build) | Everything except dense works CPU-only; official packages lack CUDA/HIP, must compile. **[V]** (colmap.github.io/install.html, faq) |
| **OpenMVS** | Densify / mesh / refine / texture | **HIP/ROCm 7+ build**: `-DOpenMVS_USE_HIP=ON -DCMAKE_HIP_ARCHITECTURES="gfx1100;gfx1201"`; CPU fallback | Classic CUDA path still default; HIP is newer. **[V]** (openMVS wiki Building) |
| **AliceVision / Meshroom** | Full photogrammetry | **CUDA only** for `DepthMap`; without NVIDIA only "Photogrammetry Draft" (CPU) | No ROCm. **[V]** (meshroom-manual requirements) |
| **OpenScan** | Capture hardware (OpenScan Mini/Cloud) + open cloud | Phone-scanner hardware; reconstruction is off-device — OpenScanCloud (self-host) or your own COLMAP+OpenMVS stack, which needs CUDA/Meshroom or HIP builds | Not a GPU photogrammetry engine itself. **[V/S]** (openscan-org docs; yschimke/openscan-tools) |
| **OpenDroneMap / WebODM** | Pipeline (OpenSfM + OpenMVS) | GPU features assume CUDA/NVIDIA | Useful for drone, not table-top tools. **[S]** |
| **Blender + COLMAP/Meshroom outputs** | cleanup, remesh, decimate, STL/3MF | CUDA/ROCm for Cycles only; mesh ops CPU | Needed regardless of reconstructor. **[U]** standard tooling |

- **ROCm on this card**: RX 9070 XT (gfx1201) is officially supported in ROCm 7.x on Ubuntu 24.04 / 22.04.5 / RHEL 9.x/10.x (and Windows ROCm via Adrenalin in recent releases) **[V]** (ROCm system requirements). **NixOS is not an AMD-ROCm-supported distro** — expect packaging/HSA overrides effort; a plain Ubuntu 24.04 container or dual-boot is the path of least resistance **[U]**.
- **NixOS note**: COLMAP, OpenMVS, Meshroom and OpenSCAD are in nixpkgs, but the HIP/ROCm builds with `gfx1201` may need custom derivations (`CMAKE_HIP_ARCHITECTURES=gfx1201`, `ROCM_PATH`, `HSA_OVERRIDE_GFX_VERSION` for consumer RDNA) **[U]**. None of this is needed if RealityScan 2.2 stays stable on Windows.
- **Recommendation**: keep RealityScan on Windows as the primary reconstructor (best-in-class on small object scans, free, now AMD-supported) and keep COLMAP 4.2+ / OpenMVS (HIP builds) as the Linux/ROCm fallback for batch/headless work. Meshroom is not a viable AMD path today.

---

## 8. Unverified / open items

- Minimum and recommended **Adrenalin driver version** for RealityScan 2.2 AMD support — not published; only forum evidence (26.6.4 works around crashes; 26.10.1/26.11.2 reported fixed).
- **API under the AMD path** — inferred HIP from crash module `amdhip64_7.dll`; no Epic statement on Vulkan/DX12/HIP.
- **Whether the requirements pages will be updated** to drop "CUDA 3.5+" — currently contradictory with the 2.2 release notes.
- **Whether headless CLI can ever run with no prior GUI login** — docs imply no (login window can block); community says GUI login once is mandatory. Not explicitly stated by Epic.
- **Runtime internet checks** — Epic forum says running offline works after install; no official offline-mode documentation for the free tier. Offline installer is paid-seat only.
- **Whether the Linux (Wine) build will add AMD** — "coming later" as of 2.2 (June 2026); no date.
- **9070 XT performance numbers** — none published; "same speed as CUDA" is an Epic claim.
- **NixOS ROCm packaging for gfx1201** — not tested here; flagged as effort, not verified.

---

## 9. Sources

Primary (Epic):
- https://www.realityscan.com/ ; https://www.realityscan.com/download ; https://www.realityscan.com/license ; https://www.realityscan.com/faq ; https://www.realityscan.com/eula
- https://www.realityscan.com/news ; https://www.realityscan.com/news/realityscan-2-2-is-here-with-full-amd-gpu-support-download-today ; https://www.realityscan.com/news/the-legacy-realitycapture-website-is-now-closed
- https://www.realityscan.com/release/realityscan-mobile-19-is-now-available
- https://dev.epicgames.com/documentation/realityscan/release-notes ; .../realityscan-2-2 ; .../realityscan-2-1 ; .../realityscan-2-1-1
- https://dev.epicgames.com/documentation/realityscan/hardware-and-software-requirements ; https://dev.epicgames.com/community/learning/knowledge-base/DB58/realityscan-hardware-and-operating-system-requirements
- https://dev.epicgames.com/documentation/realityscan/realityscan-for-linux ; .../installation-linux ; .../docker-deployment
- https://dev.epicgames.com/documentation/realityscan/getting-realityscan ; .../headless-mode ; .../command-line-operations ; .../all-commands ; .../configuration-commands
- https://dev.epicgames.com/documentation/realityscan/remote-command-plugin ; .../prerequisites-and-limitations ; .../samples-remote-command-plugin
- https://dev.epicgames.com/community/learning/knowledge-base/yzP1/realityscan-image-and-video-codecs-and-import-formats
- https://rshelp.capturingreality.com/en-US/tools/export.htm ; .../tools/closeholes.htm ; .../tutorials/scaling.htm ; .../tutorials/commandline.htm ; .../tutorials/commandline_2.htm ; .../tutorials/commandline_3.htm
- https://dev.epicgames.com/community/learning/tutorials/BX1Z/unreal-engine-realityscan-create-a-distance-definitions-file

Community / press:
- https://forums.unrealengine.com/t/gpu-error-98/2731995
- https://forums.unrealengine.com/t/amd-radeon-rx-7600-xt/2738660
- https://forums.unrealengine.com/t/realityscan-2-2-crashes-as-soon-as-i-hit-normal-detail-or-higher-mesh-on-amd-gpu-rx7800-xt-16gb-vram-with-26-8-1-drivers-also-crashes-when-colorizing-preview-model/2818690
- https://forums.unrealengine.com/t/offline-installer-for-realiyscan-2-0/2596789 ; https://forums.unrealengine.com/t/is-it-possible-to-install-epics-realityscan-software-and-successfully-generate-3d-tiles-in-an-environment-without-internet-access/2668893
- https://github.com/ivarstudios/MCP-RealityScan ; https://github.com/fkrn75/realityscan-mcp
- https://www.motionmedia.com/mm-blog/realityscan-2-2-amd-gpu-support-360-camera-workflow ; https://digitalproduction.com/2026/06/26/realityscan-2-2-widens-gpu-support/ ; https://peterfalkingham.com/2026/06/25/realityscan-2-2-finally-brings-amd-gpu-support-to-windows/
- https://radiancefields.com/platforms/realityscan ; https://wiki.licenseware.io/wiki/twinmotion-realityscan-and-metahuman-licensing/ ; https://aerocartwright.com/library/photogrammetry-linux-compared/

Alternatives:
- https://colmap.github.io/install.html ; https://colmap.github.io/faq.html
- https://github.com/cdcseacave/openMVS/wiki/Building
- https://github.com/alicevision/meshroom-manual/blob/develop/source/getting-started/requirements.md
- https://openscan-org.github.io/OpenScan-Doc/photogrammetry/software/
- https://rocm.docs.amd.com/projects/install-on-linux/en/develop/reference/system-requirements.html

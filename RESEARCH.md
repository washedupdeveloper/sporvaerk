# Research index

Five reports were written on 2026-12-19 from primary sources (repositories, release assets,
PyPI/npm metadata, vendor documentation, nixpkgs source at the channel the workstation pins)
for the five questions the plan depended on. They are copied verbatim into `docs/research/`
and are the evidence base for `DECISIONS.md`; the reports' own source lists are the citations.

| Report | Question | Drove |
| --- | --- | --- |
| `docs/research/tracefinity-packaging.md` | How is Tracefinity built and run, what does it download, where does state live, what bites on NixOS? | D3, D4, D5, M1 deliverables and acceptance |
| `docs/research/solidcraft.md` | Is SolidCraft open source, how is it packaged, what does its MCP server expose, what model drives it? | D8, M5, O8 |
| `docs/research/realityscan.md` | Can RealityScan run on Windows/NixOS with an RX 9070 XT, how is it licensed and automated? | D7, M7a |
| `docs/research/amd-rocm-wsl.md` | What GPU compute actually works on a 9070 XT under NixOS and inside WSL2? | D4, D6, O7, M6 |
| `docs/research/gridfinity-foam.md` | What already exists for Gridfinity bins, layout and shadowfoam, and what is in nixpkgs? | D2, D10, O5, O6, M2–M4 |

## Findings that changed the design

1. **The 9070 XT cannot accelerate Tracefinity.** Upstream's provider gate is `auto|cuda|cpu`,
   AMD means the MIGraphX EP which it does not register, and nixpkgs pairs ROCm 7.2.4 with an
   ORT built without MIGraphX. Tracing is CPU; GPU enters only through tool naming or a local
   LLM.
2. **This guest has no GPU compute path today.** WSL2 exposes `/dev/dxg`, not `/dev/kfd`;
   ROCm needs `librocdxg` (not in nixpkgs; NixOS-WSL #655 open) and WSL Vulkan on RDNA4 fails
   at D3D12 device creation. Any local-LLM milestone starts by deciding Windows vs a
   `librocdxg` spike.
3. **Tracefinity ships no Nix and no tarball**, only a container image and a Helm chart — and
   rootless podman is broken on this host. Packaging from source at tag `0.12.0` is the path,
   and `transparent-background` (for the `inspyrenet` tracer) is absent from nixpkgs, so the
   default tracer set excludes it and torch is not needed.
4. **Tracefinity has no database**: JSON under `STORAGE_PATH`, one uvicorn worker, and
   `u2netp.onnx` loads at import. Offline boot requires the weights pre-seeded; a state-dir
   layout is part of M1, not an afterthought.
5. **SolidCraft is open source** (`MIT OR Apache-2.0`, brand assets excluded) and ships its own
   flake, a headless CLI and a built-in MCP server (stdio or loopback HTTP with a bearer
   token). Its assistant ships no model and needs native tool calling; its own issue #4851 puts
   Muse Glimmer 30B at the 16 GB tier (11/11 on v1, 7/12 on v2) and a comment reports
   `deepseek-v4.1-flash` 12/12 — a benchmark to run, not a recommendation to trust.
6. **RealityScan 2.2 (June 2026) added AMD GPU support on Windows**, explicitly listing the
   RX 9070 XT; the Linux build (Wine, CLI-only) is NVIDIA-only. It is free under $1M revenue,
   needs an Epic account and one GUI sign-in, has full CLI/headless and `.rscmd`, and exports
   meshes (OBJ, PLY, FBX, GLB, STL, 3MF, USD) — not watertight, no STEP, scale by typed
   distance or scale bar.
7. **The gap is not tracing or single bins; it is outline(s) → drawer-scale artifact.**
   Tracefinity emits per-bin STL/3MF and per-tool SVG but no DXF, no sheet packing and no
   clearance control. `wcscr/pocketry` (AGPL-3.0) is the closest complete tool and
   `ntindle/gridfinity-space-optimizer` (MIT) is the only one found that emits a 1:1 foam
   DXF/SVG; `andymai/gridfinity-layout-tool` (AGPL-3.0) owns layout with a JSON schema.
8. **The shadowfoam method is a 90° scalpel trace**, 5 mm minimum spacing, ~10 mm base, peel
   layers; 45° is a router-cut Kaizen bevel, not the standard cut. A foam sheet is a 1:1
   top contour per tool plus an optional inset contour for a router.
9. **No STEP from our code**: `cadquery` and `build123d` are absent from nixpkgs;
   `openscad-unstable` is present and its own nixpkgs test renders 3MF headlessly; `manifold3d`
   must stay `<4` (3.5.4 in nixpkgs 26.11).
10. **16 GB VRAM sizing**: 9–14B dense Q4 fits comfortably (50–90 tok/s); 27–30B dense Q4
    (16–18 GB) does not fit; 27B Q3 (~13 GB) runs ~30–40 tok/s. Vulkan leads token generation
    ~10–15% over ROCm on gfx1201; ROCm leads prefill.

## Still unverified (carried into the milestones that depend on them)

- Whether nixpkgs `rembg 2.0.85` (vs upstream's `2.0.94`) works unmodified with Tracefinity
  0.12.0's session code — first build risk in M1.
- Whether `birefnet-lite` at ~13 GB RSS is comfortable in the guest; the host has 31 GB, but
  the service's own memory limit is set in M1.
- WSLg for the SolidCraft GUI and bridged MCP from WSL to the Windows app — M5 assumes
  headless CLI only.
- `librocdxg` in the guest (route A of M6) has never been tried on NixOS-WSL beyond one
  community workaround (`patchelf` of a distro package).
- RealityScan headless without a prior GUI sign-in; minimum AMD driver (reports: 26.6.4 works,
  26.10.1/26.11.2 reported fixed) — M7a.
- A minimum driver version for AMD GPU compute in WSL2 beyond Adrenalin 26.2.2 + ROCm 7.2.1.

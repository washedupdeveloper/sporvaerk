# AMD Radeon RX 9070 XT (RDNA4, gfx1201): local LLM and ONNX compute on NixOS and WSL2 — state of play, late 2026

Research date: 2026-12-19 (Europe/Copenhagen). All primary-source URLs were fetched on that date; community sources are dated inline.

**Bottom line**

- The RX 9070 XT has been **officially, natively supported by ROCm on Linux since ROCm 6.4.1 (May 2025)**, and is in the current ROCm 10.2.0 (2026-11-18) hardware table as `gfx1201`.[1][2][5][6] **No `HSA_OVERRIDE_GFX_VERSION` is needed** on a current stack; llama.cpp's build docs still describe the override only for *unsupported* GPUs.[25]
- **nixpkgs 26.11 ("Zokor", released 2026-12-03) still ships ROCm 7.2.4** under `pkgs.rocmPackages`.[11][13] The ROCm 10.1 bump PRs (#573885, #579527) were **closed unmerged** in Oct/Dec 2026, so 26.11 does not contain ROCm 10.x.[21][22]
- **WSL2 does work for AMD compute in 2026** — via AMD's ROCDXG (`librocdxg`) bridge over `/dev/dxg`, which AMD calls *production support* from Adrenalin 26.2.2 + ROCm 7.2.1, and a *Technology Preview* again in the unified ROCm 10.x install docs.[44][46][47] It is **not available out of the box on NixOS-WSL**.[51]
- **For LLMs, Vulkan is the lower-friction backend on this card, and it is also usually faster at token generation in 2026 benchmarks; ROCm/HIP leads at prompt processing.**[26][27] Both are supported in nixpkgs via `pkgs.llama-cpp-rocm` / `pkgs.llama-cpp-vulkan` (and `pkgs.ollama-rocm` / `pkgs.ollama-vulkan`).[16][17][12]
- **ONNX Runtime on AMD in 2026 means MIGraphX, not "ROCm EP"**: the plain ROCm EP was removed in ORT 1.23; MIGraphX EP is supported on `gfx1201` (ORT 1.29.0 / ROCm 10.2.0, and ORT 1.23.2 / ROCm 7.2.1 on WSL in AMD's matrix).[34][36][45] nixpkgs' `onnxruntime` has `rocmSupport` → MIGraphX build.[23]
- **Tracefinity's own code only knows `cpu`, `cuda`, `auto`** and its README explicitly says AMD ROCm is not supported.[56][57] On this host the supported path is **CPU**. Work-arounds exist (see §5) but none are upstream-supported.

---

## 1. ROCm and gfx1201: first release, current tier, overrides, nixpkgs

### First release

ROCm **6.4.1** (May 2025) release notes say:

> "ROCm 6.4.1 introduces support for the RDNA4 architecture-based Radeon AI PRO R9700, Radeon RX 9070, Radeon RX 9070 XT, Radeon RX 9070 GRE, and Radeon RX 9060 XT GPUs for compute workloads."[1]

The 6.4.1 Linux system-requirements table lists `AMD Radeon RX 9070 XT | RDNA4 | gfx1201 | ✅`.[2] The ROCm 6.4.1 compatibility matrix column for `gfx1201` is footnoted "For ROCm 6.4.1 … Radeon RX 9070 XT (gfx1201) … supported only on Ubuntu 24.04.2, Ubuntu 22.04.5, RHEL 9.6, RHEL 9.5, and RHEL 9.4." (search snippet of the matrix; the ROCm issue thread confirms "with the release of ROCm 6.4.1 comes official support for the 9070 and 9070XT on Linux".)

So: **6.4.1 is the first release with official gfx1201 support**; 6.4.0 did not have it (the compatibility matrix shows gfx1201 starting at the 6.4.1 column).

### Current status (late 2026)

- ROCm **10.2.0** (2026-11-18) hardware table lists "AMD Radeon RX 9000 Series | Radeon RX 9070 XT / 9070 GRE / 9070 | **gfx1201** | RDNA 4" and the AI PRO R9700/R9600D also on gfx1201.[5] It is therefore a first-class supported consumer GPU, not a "deprecated" or "community" tier.
- ROCm **7.0.1** and **7.2.4** Linux system-requirements tables likewise show RX 9070 XT `gfx1201 ✅`.[4][9] In 7.x the Radeon support matrix pinned Radeon GPUs to a narrow OS list (Ubuntu 24.04.x/22.04.5, RHEL 9.x); in 10.x the listing broadened to Ubuntu 26.04.1 / 24.04.5 / 22.04.5, RHEL 10.3 / 9.9, and Windows 11 25H2 with Adrenalin 26.11.2.[6]
- On native Windows, the Radeon 7.1 matrix listed gfx1201 (RX 9070/9070 XT) for PyTorch 2.8 + ROCm 6.4.4 components, with the caveat that "the entire ROCm stack is not yet supported on Windows"; the 10.2 matrix now lists Windows 11 25H2 + Adrenalin 26.11.2 and the 10.2 install page offers Windows pip/tarball methods.[6][61]
- ROCm release timeline for framing: 6.4.1 (May 2025), 7.0.0 (2025-09-16), 7.2.0 (2026-01-21), 7.2.4 (2026-05-29), 7.14.0 (2026-07-15), 10.0.0 (2026-08-26), 10.1.0 (2026-10-05), 10.2.0 (2026-11-18).[3][7] AMD skipped 8.x/9.x; from 7.14 TheRock became the build system, and the 7.14.x/10.x stream is separate from the long-lived 7.2.x legacy family that nixpkgs still carries.[8][21]
- PyTorch's official ROCm wheels are still published against **ROCm 7.2** (`--index-url https://download.pytorch.org/whl/rocm7.2`; the previous-versions page lists torch 2.14.1 with rocm7.2), and AMD's `repo.radeon.com` manylinux rocm-rel-7.2 README lists torch 2.7.1 through 2.10.0 builds.[53][54][55] So the PyTorch wheel ecosystem is aligned with nixpkgs' 7.2.x, not with ROCm 10.x.

### HSA_OVERRIDE_GFX_VERSION

Not needed, and should not be set. llama.cpp's `docs/build.md` documents the override only "If your GPU is not officially supported … set to a similar GPU, for example 10.3.0 on RDNA2 … or 11.0.0 on RDNA3. Note that HSA_OVERRIDE_GFX_VERSION is not supported on Windows."[25] Community benchmark posts on the scoreboard repeatedly state "no HSA_OVERRIDE_GFX_VERSION" for gfx1201 and that overriding it "breaks things" (Level1Techs, Jul 2026; ROCm scoreboard posts Dec 2026).[27] The correct value if one insisted would be `12.0.1` (12.0.1 = gfx1201, not 12.0.0) — but there is no reason to set it with any ROCm ≥ 6.4.1 or a llama.cpp built with `GPU_TARGETS=gfx1201`.

### nixpkgs attribute and version

- Attribute: **`pkgs.rocmPackages`** (an attrset / scope). Examples: `rocmPackages.clr` (HIP runtime + compiler), `rocmPackages.rocblas`, `rocmPackages.hipblas`, `rocmPackages.clr.icd` (OpenCL ICD), `rocmPackages.migraphx`, `rocmPackages.rocm-core`.[12][14]
- Version in **nixpkgs-unstable / 26.11-era**: **7.2.4**. `pkgs/development/rocm-modules/rocm-core/default.nix` on `release-26.11` has `version = "7.2.4"` (upstream tag `rocm-7.2.4` of `ROCm/rocm-systems`).[13] On `master` (checked 2026-12-19) `rocmPackages = rocmPackages_7` and that set is also 7.2.4.
- Caveat / uncertainty: ROCm 10.1 integration PR **#573885** (`rocmPackages: 7.2.3 -> 10.1.0`) was **created 2026-10-14 and closed unmerged on 2026-10-27** (state `closed`, `merged: false`); a replacement **#579527** (`7.2.4 -> 10.1`) was **closed unmerged on 2026-12-08**.[21][22] It was being split into a `rocmPackages_10` scope (PRs #579510/#579516/#579524/#579526 et al.). **Do not assume ROCm 10 in nixpkgs-unstable**; as of the branch snapshot it is 7.2.4. 7.2.4 is new enough for gfx1201 (all RDNA4 support landed in 6.4.1), so this is not a blocker for the 9070 XT.
- `rocmPackages.clr.gpuTargets` includes `"1201"` ("RX 9070 + XT") and `"1200"` ("RX 9060").[14] The llama-cpp and ollama nixpkgs expressions use `rocmGpuTargets ? rocmPackages.clr.localGpuTargets or rocmPackages.clr.gpuTargets` as the default build target list, so a plain nixpkgs ROCm build covers gfx1201 (building for the whole list is slow/large; you can narrow it with `rocmGpuTargets = [ "gfx1201" ]` if you accept a from-source rebuild).[15][18]
- Also relevant: nixpkgs 26.11's **PyTorch is 2.15.0** and its source has the `rocmSupport ? config.rocmSupport` path with `gpuTargets` (so `python3Packages.torch.override { rocmSupport = true; }` is the ROCm PyTorch path in nixpkgs).[24]

---

## 2. AMD GPU compute inside WSL2 in 2026 — what is and is not supported

WSL2 does not expose `/dev/kfd` or `/dev/dri`; the GPU is reached through Microsoft's `/dev/dxg` (dxgkrnl → Windows WDDM driver), and user-mode libraries live under `/usr/lib/wsl/lib` (`libdxcore.so`, `libd3d12.so`).[43] Everything below follows from that.

### 2a. ROCm on WSL2 — supported, via ROCDXG (`librocdxg`)

- AMD's WSL how-to: "AMD is introducing **production support** for the open-source ROCDXG (librocdxg) WSL solution with **Adrenalin 26.2.2 + ROCm 7.2.1**." ROCDXG "communicates with the Windows GPU driver through Microsoft's DXCore interface (/dev/dxg)". Legacy `roc4wsl` (RSL packages + `--usecase=wsl`) is replaced by a standalone user-mode library that ships with the Windows Adrenalin driver / ROCm packages.[44]
- WSL support matrix (ROCm 7.2.1, Radeon build): supported hardware **includes AMD Radeon RX 9070 XT**, RX 9070, RX 9070 GRE, AI PRO R9700, RX 9060 XT, RDNA3 parts; frameworks with "Official production support" on WSL: **PyTorch 2.9.1**, **ONNX Runtime 1.23.2**, TensorFlow 2.20, Triton 3.5.1.[45] So AMD's own matrix claims ONNX Runtime on WSL is officially supported at that version.
- In the unified 10.x docs WSL is again labelled a **Technology Preview**: "WSL2 support in ROCm 10.2.0 is a Technology Preview and has known issues … AI workloads (PyTorch and llama.cpp) running on **Ryzen APUs** under WSL2 might fail with an illegal memory access error. As a workaround, use ROCm 10.1.0 …"[46] The 10.2.0 known-issues list adds a GPU TDR event on ROCm 10.2 under WSL2 for a vLLM gpt-oss-20b workload, and a Valgrind-on-WSL hang on Radeon GPUs with high system RAM; neither is specific to gfx1201.[5]
- ROCm 10.1.0 release notes: "WSL2 support now included in TheRock artifacts (Technical preview) … The ROCr runtime automatically detects a WSL2 environment by checking for /dev/dxg and loads librocdxg accordingly, so no manual configuration is required in the common case. This technical preview launch targets Ubuntu through `.deb` packages and Python wheels; RPM packages are not in scope."[47] `librocdxg`'s own repo says newer releases no longer need `HSA_ENABLE_DXG_DETECTION=1`, which was required for legacy ROCm releases (removed starting with ROCm 7.13).[48]
- Independent confirmation on exactly this GPU: ROCm/librocdxg issue #74 (2026-07-11), "ROCm + RX 9070 XT (gfx1201/RDNA4) working via librocdxg on WSL2 (Ubuntu 26.04)": "Confirming that ROCm HIP compute (not just Vulkan) works on an AMD Radeon RX 9070 XT (gfx1201, RDNA4) inside WSL2, via librocdxg … installed via the official .deb (rocdxg-roct_1.2.0_amd64.deb) … no HSA_ENABLE_DXG_DETECTION needed and no persistence issues across reboots." It reports TinyLlama-1B Q4_K `pp512 19,837.99 t/s / tg128 280.70 t/s` and Mistral-Nemo-12B Q4_K_M holding 94% GPU compute utilisation over 15 runs with no HIP errors (Ubuntu 26.04, ROCm 7.13 pre-release).[49] (Community issue report, not AMD's own validation — but consistent with the matrix.)
- What ROCm-on-WSL2 still does **not** give you: `rocm-smi`/profiling counters are limited or unsupported (`rocprof`, debugger not supported on WSL; AMD SMI is "experimental"); per-process GPU usage is unavailable under WSL; vLLM's V2 model runner needed a pinned-memory fix under WSL.[48][52] Docs also say "mGPU configuration and MIGraphX are not currently supported by WSL" in the legacy 7.x Radeon docs (that statement is from the old Radeon-only WSL guide and conflicts with the 7.2.1 WSL matrix listing ONNX/MIGraphX production support — flagging as a documentation inconsistency; prefer the newer matrix).[45][52]
- **NixOS-on-WSL specifically**: NixOS-WSL issue **#655 "Add AMD ROCm support" is still open**; it notes ROCm under WSL needs a stub runtime (historically `hsa-runtime-rocr4wsl-amdgpu`, now `librocdxg`), which NixOS-WSL does not provide; the issue author worked around it by fetching a distro package and `patchelf`-ing it.[51] Nothing in nixpkgs 26.11 packages `librocdxg` (no occurrence in `all-packages.nix`). So **on a NixOS-WSL distro, ROCm will not see the GPU unless you supply `librocdxg` yourself** (e.g. a derivation wrapping the `rocdxg-roct_*.deb` or a source build with the Windows SDK). On bare-metal NixOS this issue does not arise.

### 2b. DirectML on WSL2

Supported in principle: Microsoft's "GPU accelerated ML training in WSL" doc explicitly covers "TensorFlow-DirectML and PyTorch-DirectML on your AMD, Intel, or NVIDIA graphics card", with `MESA_D3D12_DEFAULT_ADAPTER_NAME` for multi-GPU selection.[42] Caveats: that page documents `torch-directml`/`tensorflow-directml` (legacy, Python 3.7-era conda instructions) and ONNX Runtime's DirectML EP is Windows-only,[38] **DirectML itself is now in "sustained engineering"/maintenance mode** — "no new feature development has moved to Windows ML", "no new operator coverage, no new hardware-specific optimizations" planned — and Microsoft steers new Windows pipelines to vendor EPs or the **WebGPU EP** (Dawn → D3D12) instead.[39][40] Windows ML 2.x also marks the AMD MIGraphX EP **deprecated**.[41] DirectML is not a path Tracefinity or llama.cpp can use today (ONNX Runtime's DirectML EP is Windows-only and not reachable from a Linux nixpkgs build).

### 2c. Vulkan via `/dev/dxg` (Mesa Dozen / RADV)

- **RADV does not run in WSL** (it needs the native `amdgpu`/KFD path). WSL Vulkan acceleration requires **Mesa's Dozen (`dzn`) driver** — Vulkan-over-D3D12 — which upstream distros often do not ship in `mesa-vulkan-drivers`; llama.cpp Discussion #26729 shows building Mesa with `-Dvulkan-drivers=microsoft-experimental` and pointing `VK_DRIVER_FILES` at `dzn_icd.x86_64.json`, giving hardware Vulkan in WSL at roughly **2/3 of native Windows speed** on an Intel iGPU (and one reply reports 8–40× slower on an Arc Pro B60).[30]
- **On RDNA4 this is currently fragile**: microsoft/WSL issue #42301 (opened 2026-11-18, auto-closed for inactivity 2026-11-25), "D3D12 device creation fails on AMD Radeon RX 9070 XT (RDNA4): `ID3D12DeviceFactory::CreateDevice failed`, so Mesa d3d12/dzn fall back to llvmpipe" — on Windows 11 26H2 / WSL 3.0.5 / Mesa 26.2.7 / driver 32.0.32015.16001, D3D12 `CreateDevice` fails inside the AMD UMD, leaving Vulkan on llvmpipe only.[50] Treat WSL-Vulkan-on-RDNA4 as **not reliably available** in late 2026.
- Conclusion for WSL: **ROCm/HIP via ROCDXG is the supported and reliable GPU-compute route for a 9070 XT in WSL2**; Vulkan-in-WSL is experimental and has an open RDNA4 D3D12 failure; DirectML is legacy/maintenance-mode.

---

## 3. Best way to run a local LLM on the 9070 XT under NixOS

### llama.cpp upstream backends

`docs/build.md` documents:
- **HIP (ROCm)**: `-DGGML_HIP=ON -DGPU_TARGETS=gfx1201`; "If necessary, adapt GPU_TARGETS to the GPU arch"; override only for unsupported cards.[25]
- **Vulkan**: `-DGGML_VULKAN=ON`, needs Vulkan headers/loader, builds Shaderc from source.[25]
- A new **HRX** backend (RDNA3/3.5/4 incl. gfx1201, "ROCm is not required", experimental) that currently supports only a handful of ops and is aimed at the TinyStories test model — not production.[25]
- AMD's own "llama.cpp inference on ROCm" page lists **Ubuntu 26.04 / 24.04 and Windows 11** prerequisites and points at the community `lemonade-sdk/llamacpp-rocm` nightly builds that bundle the ROCm runtime per architecture (including Windows and gfx1201); it requires `video`/`render` group membership, `libgomp1`, `libcurl4`.[31]

### nixpkgs packages and override knobs (release-26.11)

From `pkgs/top-level/all-packages.nix` and the per-package expressions:
- **`pkgs.llama-cpp`** — base package; `rocmSupport ? config.rocmSupport` (default false), `vulkanSupport ? false`, `cudaSupport ? config.cudaSupport`, `rocmGpuTargets ? rocmPackages.clr.localGpuTargets or rocmPackages.clr.gpuTargets`. Flags map to CMake `GGML_HIP`, `GGML_VULKAN`, `GGML_CUDA`. ROCm inputs are `clr`, `hipblas`, `rocblas`.[15]
- **`pkgs.llama-cpp-rocm`** — defined as `(llama-cpp.override { rocmSupport = true; })`.[16]
- **`pkgs.llama-cpp-vulkan`** — `(llama-cpp.override { vulkanSupport = true; })`.[17] The NixOS Wiki documents these same flavours as `llama-cpp`, `llama-cpp-rocm`, `llama-cpp-vulkan`.[60]
- So both flags exist; you can also write `pkgs.llama-cpp.override { rocmSupport = true; rocmGpuTargets = [ "gfx1201" ]; }`.
- **NixOS module** `services.llama-cpp` (26.11, RFC42-settings style): `package`, `settings` (freeform → llama-server args), `openFirewall`; `DynamicUser`, `PrivateDevices = false` for GPU access. Set `package = pkgs.llama-cpp-vulkan;` or `pkgs.llama-cpp-rocm;`.[19] Migration note: `model`, `port`, `extraFlags` etc. moved under `settings`.
- **`pkgs.ollama-rocm` / `pkgs.ollama-vulkan` / `pkgs.ollama-cuda`** exist as `ollama.override { acceleration = "rocm" | "vulkan"; }`; the base `ollama` defaults to CPU unless `config.rocmSupport` is set.[12][18] `services.ollama` takes `package`, `acceleration` (deprecated in favour of `package`), `rocmOverrideGfx` (sets `HSA_OVERRIDE_GFX_VERSION`; leave null for gfx1201), `loadModels`, etc. The module adds the `render` group for `/dev/dri` access and sets `PrivateDevices = false`.[20] Ollama's own docs list gfx1201 (RX 9070 XT) as a ROCm target and require a "ROCm v7 driver on Linux" for the ROCm path; Vulkan is the additional fallback.[32] Ollama's Windows ROCm list still omits 9000-series, but Linux includes 9070 XT.[32] Upstream fixed gfx1201 detection in Jul 2026 (issue #10430 closed as completed 2026-07-24).[33]
- Note on which is cached: nixpkgs' `llama-cpp-rocm` is built with the full `gpuTargets` list by default, so a narrowed `rocmGpuTargets` forces a local rebuild; the default attr is more likely substituted on cache.nixos.org. Worth checking with `nix path-info`/`nix build --dry-run` before choosing.

### ROCm vs Vulkan reliability and speed for gfx1201

- **Reliability**: ROCm works natively and is the AMD-supported path, but has a history of RDNA4 sharp edges in 2026 — hipBLASLt Tensile library path issues for gfx1201 (community reports), multi-GPU segfault reports on gfx1201, and `ROCBLAS_USE_HIPBLASLT=0` workarounds (llama.cpp #22927).[i] Vulkan on RADV has no ROCm dependency and Just Works in nixpkgs, but has known RDNA4-specific regressions (Vulkan tg degrades ~36% from short prompt to 50k context, llama.cpp #24483; a prefill regression from a MoE tile change, #29892) and one disputed "5–7× slower" report (#26663) that a diagnostic bundle showed to be false (Vulkan was 1.15–1.96× faster than HIP at tg in that test).[28][29]
- **Speed**, same protocol (llama-bench Llama-2-7B Q4_0, `-ngl 100`), from llama.cpp's scoreboards:
  - **Vulkan (RADV), FA on**: pp512 **6544.69 ± 4.44**, tg128 **143.74 ± 0.25** (daniandtheweb, Dec 1 2026, build e5cd6e3, Mesa 26.2.x/RADV GFX1201, `KHR_coopmat_m1`); FA off: 6006 / 138.5.[26] A second reporter (Dec 15 2026) got 5444–5502 pp512 and 132.6–132.7 tg128 on official release binaries, i.e. 8–24% below the scoreboard row — flagging that "scoreboard ceiling" is not guaranteed.[26]
  - **ROCm/HIP**: scoreboard row **5055.19 pp512 / 101.27 tg128** (@firefox42, 9c35706); a follow-up Dec 17 2026 on Fedora 44 / ROCm 7.1.1 / build add4be3 gave ROCm FA on **5599.62 pp512 / 126.28 tg128** vs Vulkan 4920/… on the same machine, with Vulkan still ahead at tg by ~14% and ROCm ahead at pp512 ("ROCm prompt processing improved a lot since July and is now stable; token generation barely moved, and Vulkan still leads tg128 by ~14%").[27]
  - Reading: **Vulkan wins tg by ~10–15%; ROCm wins or ties pp512.** For an interactive assistant, tg matters most; for long-prompt prefill (agent loops), HIP's pp advantage is real. Both are usable; Vulkan needs no ROCm at all in NixOS (a real advantage if you also care about not touching the amdgpu stack).
  - A Sep 2026 measurement on the 32 GB R9700 (same gfx1201 die, so architecture-representative) found **no performance lever in the ROCm version**: ROCm 7.2.4 vs 10.1 changed prefill by 6% and decode by <1% ("For llama.cpp on gfx1201, the ROCm version is not a lever"). It also shows the value of **MTP speculative decoding**: Qwen3.8-27B IQ4_NL (15.21 GiB) went from 27.1 t/s decode without speculation to 46.2 t/s with an MTP draft of 2.[t] That matters for a 16 GB 9070 XT only if the 27B fits at all (see §6).
- **Ollama** specifically: on gfx1201 Ollama's ROCm runner is `rocm_v7_2`; a WSL2 write-up (Dec 2026) notes that re-running Ollama's Linux installer can drop the `rocm_v7_2` backend and silently fall back to CPU — a reminder to *verify* `ollama ps`/server logs show GPU.[s] In nixpkgs you avoid that entirely by pinning `services.ollama.package = pkgs.ollama-rocm` (or `-vulkan`).[18]
- Recommendation for this ecosystem: **`pkgs.llama-cpp-vulkan` as the default** (zero ROCm dependency, best tg, matches community consensus), with `pkgs.llama-cpp-rocm` as an alternative when prefill dominates or when you also want ROCm for PyTorch. On NixOS-WSL, Vulkan is the only option that does not require hand-supplying `librocdxg`, but see §2c (RDNA4 dzn is currently broken in WSL) — i.e. on WSL you likely have **no GPU LLM path at all without `librocdxg`**, so bare-metal NixOS is the sane target for this part.

---

## 4. ONNX Runtime on AMD in 2026

- **The plain "ROCm Execution Provider" is gone**: "ROCm Execution Provider has been removed since 1.23 release. Please migrate your applications to use the MIGraphX Execution Provider. ROCm 7.0 is the last officially AMD supported distribution of this provider."[34]
- **MIGraphX EP** is the AMD path. The ONNX Runtime docs describe it as "uses AMD's Deep Learning graph optimization engine to accelerate ONNX model on AMD GPUs", with prebuilt binaries for most bindings and an explicit provider-options struct.[35] AMD's AI-ecosystem doc: "ONNX Runtime accelerates machine learning inference using the AMD MIGraphX execution provider … **ONNX Runtime 1.29.0** is currently supported on … `gfx1200`, `gfx1201`, `gfx1100`, `gfx1101`, `gfx1102` Radeon GPUs", Python 3.12, ROCm 10.2.0, installed via pip: `onnxruntime-ep-migraphx==1.0.0+rocm10.2.0` plus `migraphx-libs` from AMD's index.[36] MIGraphX 2.19.0 itself lists gfx1201 as supported.[i]
- On WSL: AMD's WSL matrix lists **ONNX Runtime 1.23.2 / ROCm 7.2.1 as "Official production support"** with MIGraphX data types FP32/FP16/INT8.[45]
- **MS Windows side**: Windows ML 2.x deprecates the MIGraphX EP; in-box EPs are CPU, DirectML (legacy) and an experimental "CG" EP; downloadable vendor EPs include OpenVINO, TensorRT-RTX, QNN — and MIGraphX is marked `(Deprecated)`.[41] So "native Windows ONNX on AMD" is DirectML or WebGPU, both of which Microsoft now describes as compatibility paths rather than performance paths.[38][39][40]
- **Practical answer for IS-Net / BiRefNet saliency models**: these are small conv/transformer segmentation nets (~44M params for IS-Net, ~200M+ for BiRefNet variants). They run in well under a second to a few seconds on CPU (Tracefinity's own numbers: IS-Net ~0.8 s CPU, BiRefNet-Lite ~3.6 s CPU, InSPyReNet ~2.8 s).[56] MIGraphX EP *should* load ONNX models that use standard ops (conv, resize, concat, matmul), and Ultralytics documents automatic MIGraphX selection for YOLO exports on ROCm.[i] But:
  - No primary source was found benchmarking IS-Net/BiRefNet under MIGraphX on gfx1201; MIGraphX operator coverage for BiRefNet's Swin/Deformable-attention blocks is unverified. **Flag as uncertain.**
  - Getting MIGraphX working on NixOS means `python3Packages.onnxruntime.override { rocmSupport = true; }` (nixpkgs builds `onnxruntime` 1.27.1 with `onnxruntime_USE_MIGRAPHX` and MIGraphX/rccl/miopen deps),[23] or pip wheels against an imperatively installed ROCm 10.2 — neither is nicely aligned with nixpkgs' ROCm 7.2.4 (the pip plugin is pinned to `+rocm10.2.0`). This version skew is the main practical blocker on NixOS right now.
  - Therefore, for saliency: **CPU is the realistic supported path**; MIGraphX is *technically* supported by AMD on this GPU but is not drop-in for a nixpkgs-ROCm-7.2.4 stack and is untested for these architectures.

---

## 5. Can Tracefinity's ONNX models be accelerated on the 9070 XT?

Short answer: **not without modifying Tracefinity. CPU is the supported path.**

- Tracefinity's README: "All local models run on CPU by default. No GPU needed. If you have an NVIDIA GPU with CUDA, you can optionally enable GPU acceleration … **Intel Arc and AMD ROCm GPUs are not supported.**"[56]
- Its code confirms the gate: `TRACEFINITY_ONNX_PROVIDER` must be one of `auto | cuda | cpu`; `get_onnx_providers()` checks only for `CUDAExecutionProvider` and otherwise returns `["CPUExecutionProvider"]`; `requirements-gpu.txt` is `onnxruntime-gpu[cuda,cudnn]>=1.23.0`.[57][59] The `rembg` call path is `new_session(model, providers=providers)` and logs the actual providers.[58] InSPyReNet is loaded through PyTorch (`torch.cuda.is_available()` / `mps` / `cpu`) — so if PyTorch-ROCm were installed it would pick `cuda` on ROCm automatically ("cuda" is HIP on ROCm builds).[58]
- Realistic options, in increasing order of effort:
  1. **CPU (baseline, supported).** IS-Net ~0.8 s per trace; BiRefNet-Lite ~3.6 s. For a hobby tool this is fine; the 9070 XT accelerates nothing here.
  2. **Patch Tracefinity to accept `MIGraphXExecutionProvider`** — the code change is small (a new provider branch in `ort_runtime.py`, registering the plugin EP), but you inherit the NixOS ROCm 7.2.4 vs MIGraphX-10.2-pip skew, and you must validate BiRefNet ops. Unverified; no upstream issue/PR for AMD support found.
  3. **PyTorch-ROCm route for InSPyReNet** (`torch.cuda.is_available()` is true under ROCm) — only helps the InSPyReNet tracer, not the IS-Net/BiRefNet ONNX ones. Needs `python3Packages.torch.override { rocmSupport = true; }`, a large build.
  4. **ONNX Runtime WebGPU EP** (Dawn → Vulkan on Linux, D3D12 on Windows). This is the generic cross-vendor GPU EP ONNX Runtime ships today, as a plugin EP (`onnxruntime-ep-webgpu`, ORT ≥ 1.24.4, requires system `libvulkan.so.1`).[37] It is not registered in Tracefinity, its op coverage for BiRefNet is unverified, and the `ort` Rust bindings still call WebGPU "experimental"/"may produce incorrect results" (Microsoft's Windows ML 2.5.96+ treats its WebGPU EP as non-experimental, but that is the Windows path). Not a path I'd rely on; **no primary evidence of IS-Net/BiRefNet on WebGPU was found**.
  5. **DirectML** — Windows-only, absent from a Linux nixpkgs stack, and in maintenance mode. Not applicable.
- Also worth noting: Tracefinity can name tools via a local **Ollama vision model** (`TOOL_LABEL_PROVIDER=ollama`), which *would* run on the 9070 XT through `ollama-rocm`/`ollama-vulkan` — that is the one place GPU acceleration legitimately enters the Tracefinity flow, and it does not require touching its ONNX code.[56]

---

## 6. GGUF in the 10–30B range on 16 GB RDNA4

**Sizing** (what fits in 16 GB after ~1–1.5 GB for KV/context/compute):

| Class | Typical Q4_K_M size | Fits 16 GB? | Expected decode on this card |
|---|---|---|---|
| 9–14B dense | 5.4–8.4 GB | Yes, comfortably (leaves 6–9 GB for a long context) | ~55–90 tok/s reported (e.g. Qwen3.5 9B ~62 t/s Vulkan; Qwen3 14B ~52 t/s Ollama ROCm) |
| 20B MoE (gpt-oss:20b, 3.6B active) | ~12–13 GB | Yes | ~90 tok/s reported (Ollama ROCm) |
| 27–30B dense Q4_K_M | 16–18 GB | **No** — spills to CPU | 6–11 tok/s reported (partial offload); 27 t/s no-spec / 46 t/s MTP at 15.2 GB on a 32 GB R9700 (same die)[t] |
| 27–30B dense Q3_K_M / IQ3 | 11–14 GB | Yes, tight | ~30–40 tok/s (bandwidth ceiling ~49 tok/s) |
| 30–35B MoE (A3B-class, Q4) | 18 GB | Partial | ~20–30 tok/s reported (52/48 CPU/GPU split) |

The 640 GB/s memory bandwidth (AMD's gfx-specs table: RX 9070 XT, 16 GiB, 64 CUs, gfx1201) sets the ceiling: a fully resident 27B Q4 (16.2 GB) has a hard bandwidth limit of ~39 tok/s even at 100% efficiency; at realistic 65–75% you get ~26–30 tok/s, and it does not actually fit. Q3_K_M at ~13 GB is the sweet spot for 27B on this card (~35 tok/s reported by third-party trackers). Dense 27B+ at Q4 is the "anti-pick": one measured run got 6.3 tok/s with a ~17 GB file on 16 GB.[10][62][i]

**Reported numbers** (community, not controlled benchmarks — treat as indicative):
- Vulkan scoreboard Llama-2-7B Q4_0: 137–144 tok/s tg128, 5.0–6.5k pp512 on this card.[26]
- Qwen3.5 9B Q6_K_XL, Vulkan, 65k ctx: 62 t/s (digtvbg benchmark, Sep 2026, cited on llamaperf); vLLM ROCm 7.2 on the same 48 t/s.[62]
- Qwen3.6 27B Omnimerge (fits at IQ3-ish), llama.cpp + speculative decoding: ~46 t/s gen at 16k ctx (Oct 2026).[62]
- Qwen3.6 27B at ~19 GB, Ollama partial 61/39 GPU/CPU: 11.2 t/s gen / 180 t/s prefill.[62]
- Qwen4 35B-A3B Q4_K_M, 48/52 split: 21.7 t/s gen / 232 t/s prefill.[62]
- Qwen3 14B Q4_K_M: 52 t/s (Ollama ROCm); Gemma-4 12B Q4: 54–65 t/s depending on backend.[i]

**Caveats to plan around**: Vulkan tg degrades ~22–36% going from short prompt to 10k–50k context on this card (llama.cpp #24483, 2026-06-11), so a 27B at long context will be much slower than the headline; ROCm's FlashAttention path improved a lot by Dec 2026 but still trails Vulkan at tg.[27][28] For 16 GB, the honest picks are **9–14B dense at Q5/Q6 leaving context room, or a 3B-active MoE at Q4**; 27B is Q3-only territory.

---

## Sources

Numbered sources below are rendered from the citation ledger; they are the pages fetched and read on 2026-12-19. `[i]`/`[s]`/`[t]` claims are lower confidence and listed in the next section.

[1] https://rocm.docs.amd.com/en/docs-6.4.1/about/release-notes.html — ROCm 6.4.1 release notes (2025)
[2] https://rocm.docs.amd.com/projects/install-on-linux/en/docs-6.4.1/reference/system-requirements.html — ROCm 6.4.1 system requirements (Linux)
[3] https://rocm.docs.amd.com/en/docs-7.0.0/about/release-notes.html — ROCm 7.0.0 release notes (2025-09-16)
[4] https://rocm.docs.amd.com/projects/install-on-linux/en/docs-7.0.1/reference/system-requirements.html — ROCm 7.0.1 system requirements (Linux)
[5] https://rocm.docs.amd.com/en/latest/about/release-notes.html — ROCm Core SDK 10.2.0 release notes (2026-11-18)
[6] https://rocm.docs.amd.com/en/latest/compatibility/compatibility-matrix.html — ROCm 10.2.0 compatibility matrix
[7] https://rocm.docs.amd.com/en/latest/release/versions.html — ROCm release history
[8] https://rocm.docs.amd.com/en/latest/about/transition-guide-TheRock.html — ROCm transition guide from legacy release stream (TheRock)
[9] https://rocm.docs.amd.com/projects/install-on-linux/en/docs-7.2.4/reference/system-requirements.html — ROCm 7.2.4 system requirements (Linux)
[10] https://rocm.docs.amd.com/en/latest/reference/gpu-specs.html — AMD GPU specifications (ROCm 10.2.0)
[11] https://nixos.org/manual/nixos/stable/release-notes — NixOS 26.11 release notes
[12] https://github.com/NixOS/nixpkgs/blob/release-26.11/pkgs/top-level/all-packages.nix — nixpkgs release-26.11 all-packages.nix
[13] https://github.com/NixOS/nixpkgs/blob/release-26.11/pkgs/development/rocm-modules/rocm-core/default.nix — nixpkgs release-26.11 rocm-core (version 7.2.4)
[14] https://github.com/NixOS/nixpkgs/blob/release-26.11/pkgs/development/rocm-modules/clr/default.nix — nixpkgs release-26.11 clr (gpuTargets incl. 1201)
[15] https://github.com/NixOS/nixpkgs/blob/release-26.11/pkgs/by-name/ll/llama-cpp/package.nix — nixpkgs release-26.11 llama-cpp package
[16] https://github.com/NixOS/nixpkgs/blob/release-26.11/pkgs/by-name/ll/llama-cpp-rocm/package.nix — nixpkgs release-26.11 llama-cpp-rocm package
[17] https://github.com/NixOS/nixpkgs/blob/release-26.11/pkgs/by-name/ll/llama-cpp-vulkan/package.nix — nixpkgs release-26.11 llama-cpp-vulkan package
[18] https://github.com/NixOS/nixpkgs/blob/release-26.11/pkgs/by-name/ol/ollama/package.nix — nixpkgs release-26.11 ollama package
[19] https://github.com/NixOS/nixpkgs/blob/release-26.11/nixos/modules/services/misc/llama-cpp.nix — NixOS 26.11 services.llama-cpp module
[20] https://github.com/NixOS/nixpkgs/blob/release-26.11/nixos/modules/services/misc/ollama.nix — NixOS 26.11 services.ollama module
[21] https://github.com/NixOS/nixpkgs/pull/573885 — nixpkgs PR #573885 rocmPackages 7.2.3 -> 10.1.0 (closed unmerged)
[22] https://github.com/NixOS/nixpkgs/pull/579527 — nixpkgs PR #579527 rocmPackages 7.2.4 -> 10.1 (closed unmerged)
[23] https://github.com/NixOS/nixpkgs/blob/release-26.11/pkgs/by-name/on/onnxruntime/package.nix — nixpkgs release-26.11 onnxruntime package (rocmSupport/MIGraphX)
[24] https://github.com/NixOS/nixpkgs/blob/release-26.11/pkgs/development/python-modules/torch/source/default.nix — nixpkgs release-26.11 PyTorch source (rocmSupport)
[25] https://github.com/ggml-org/llama.cpp/blob/master/docs/build.md — llama.cpp docs/build.md (HIP, HRX, Vulkan)
[26] https://github.com/ggml-org/llama.cpp/discussions/10879 — llama.cpp Discussion #10879: Performance of llama.cpp with Vulkan
[27] https://github.com/ggml-org/llama.cpp/discussions/15021 — llama.cpp Discussion #15021: Performance of llama.cpp on ROCm
[28] https://github.com/ggml-org/llama.cpp/issues/24483 — llama.cpp issue #24483: Vulkan TG degradation at large context on RDNA4
[29] https://github.com/ggml-org/llama.cpp/issues/26663 — llama.cpp issue #26663: Vulkan slowdown on RX 9070 XT (disputed)
[30] https://github.com/ggml-org/llama.cpp/discussions/26729 — llama.cpp Discussion #26729: Vulkan in WSL2 via Mesa dzn
[31] https://rocm.docs.amd.com/projects/ai-ecosystem/en/latest/inference/llamacpp.html — ROCm AI Ecosystem: llama.cpp inference on ROCm
[32] https://docs.ollama.com/gpu — Ollama hardware support
[33] https://github.com/ollama/ollama/issues/10430 — Ollama issue #10430: adding RX 9070 / 9070 XT support
[34] https://onnxruntime.ai/docs/execution-providers/ROCm-ExecutionProvider.html — ONNX Runtime ROCm Execution Provider (removed since 1.23)
[35] https://onnxruntime.ai/docs/execution-providers/MIGraphX-ExecutionProvider.html — ONNX Runtime MIGraphX Execution Provider
[36] https://rocm.docs.amd.com/projects/ai-ecosystem/en/latest/inference/onnxruntime.html — Install ONNX Runtime for ROCm (1.29.0, gfx1201)
[37] https://onnxruntime.ai/docs/execution-providers/WebGPU-ExecutionProvider.html — ONNX Runtime WebGPU Execution Provider
[38] https://onnxruntime.ai/docs/execution-providers/DirectML-ExecutionProvider.html — ONNX Runtime DirectML Execution Provider
[39] https://learn.microsoft.com/en-us/windows/ai/directml/dml-version-history — DirectML version history (sustained engineering)
[40] https://learn.microsoft.com/en-us/windows/ai/new-windows-ml/webgpu-ep — Windows ML WebGPU execution provider (2026-12-09)
[41] https://learn.microsoft.com/en-us/windows/ai/new-windows-ml/supported-execution-providers — Windows ML execution providers (MIGraphX deprecated in WinML 2.x)
[42] https://learn.microsoft.com/en-us/windows/wsl/tutorials/gpu-compute — Get started with GPU acceleration for ML in WSL (Microsoft)
[43] https://learn.microsoft.com/en-us/windows/wsl/faq — WSL FAQ (/dev/dxg)
[44] https://rocm.docs.amd.com/projects/radeon-ryzen/en/latest/docs/install/installrad/wsl/howto_wsl.html — WSL How-to guide - Use ROCm on Radeon
[45] https://rocm.docs.amd.com/projects/radeon-ryzen/en/latest/docs/compatibility/compatibilityrad/wsl/wsl_compatibility.html — WSL support matrices by ROCm version (7.2.1)
[46] https://rocm.docs.amd.com/en/latest/install/rocm.html — Install AMD ROCm 10.2.0 (WSL2 Technology Preview)
[47] https://rocm.docs.amd.com/en/docs-10.1.0/about/release-notes.html — ROCm 10.1.0 release notes (WSL2 TheRock technical preview)
[48] https://github.com/ROCm/librocdxg — ROCm/librocdxg README (ROCDXG)
[49] https://github.com/ROCm/librocdxg/issues/74 — ROCm/librocdxg issue #74: RX 9070 XT on WSL2 via librocdxg
[50] https://github.com/microsoft/WSL/issues/42301 — microsoft/WSL issue #42301: D3D12 device creation fails on RX 9070 XT
[51] https://github.com/nix-community/NixOS-WSL/issues/655 — NixOS-WSL issue #655: Add AMD ROCm support (open)
[52] https://rocm.docs.amd.com/projects/radeon-ryzen/en/docs-7.1/docs/limitations/limitationsrad.html — ROCm on Radeon limitations (WSL known issues)
[53] https://pytorch.org/get-started/previous-versions — PyTorch previous versions (ROCm 7.2 wheels)
[54] https://download.pytorch.org/whl/rocm7.2 — PyTorch ROCm 7.2 wheel index
[55] https://repo.radeon.com/rocm/manylinux/rocm-rel-7.2/README.html — ROCm PyTorch wheel install instructions (rocm-rel-7.2)
[56] https://github.com/tracefinity/tracefinity — Tracefinity README
[57] https://github.com/tracefinity/tracefinity/blob/main/backend/app/services/ort_runtime.py — Tracefinity backend/app/services/ort_runtime.py
[58] https://github.com/tracefinity/tracefinity/blob/main/backend/app/services/ai_tracer.py — Tracefinity backend/app/services/ai_tracer.py
[59] https://github.com/tracefinity/tracefinity/blob/main/backend/requirements-gpu.txt — Tracefinity backend/requirements-gpu.txt
[60] https://wiki.nixos.org/wiki/Llama-cpp — NixOS Wiki: Llama-cpp
[61] https://rocm.docs.amd.com/projects/radeon-ryzen/en/docs-7.1/docs/compatibility/compatibilityrad/windows/windows_compatibility.html — Windows support matrices by ROCm version (Radeon)
[62] https://llamaperf.com/gpu/rx-9070-xt-16gb/reports — llamaperf: AMD RX 9070 XT 16GB user reports

---

## Secondary and snippet-only sources (lower confidence)

These support claims marked `[i]`, `[s]`, `[t]` in the text above, or are pages that were only seen as search snippets and could not be fully fetched.

- `[i]` MIGraphX 2.19.0 documentation (supported GPU list incl. gfx1201): https://rocm.docs.amd.com/_/downloads/AMDMIGraphX/en/latest/pdf/ (fetched via search snippet, 2026-12).
- `[i]` Ultralytics AMD integration docs (automatic `MIGraphXExecutionProvider` selection for ONNX on ROCm): https://docs.ultralytics.com/integrations/amd
- `[i]` llama.cpp issue #22927 (dual gfx1201 segmentation faults, `ROCBLAS_USE_HIPBLASLT=0` workaround): https://github.com/ggml-org/llama.cpp/issues/22927
- `[i]` llama.cpp issue #29892 (Vulkan ~12% prefill regression on RDNA4 from MoE tile selection; fixed by #29936): https://github.com/ggml-org/llama.cpp/issues/29892
- `[i]` Third-party speed summaries: https://localaimaster.com/blog/rx-9070-xt-local-ai ; https://canitrun.dev/gpus/rx-9070-xt/ ; https://www.llamabuilds.ai/gpus/rx-9070-xt
- `[i]` Level1Techs forum "I need an AI sanity check (9700 Pro x2)" (Jul 2026; "Do not set HSA_OVERRIDE_GFX_VERSION" on gfx1201, ROCm 7.2.x vs Ubuntu 26.04 mismatch): https://forum.level1techs.com/t/i-need-an-ai-sanity-check-9700-pro-x2/252453
- `[s]` wrinklybeef/local-ai-rx9070xt-wsl2 (Dec 2026; Ollama `rocm_v7_2` runner dropped by re-running the Linux installer under WSL2): https://github.com/wrinklybeef/local-ai-rx9070xt-wsl2
- `[t]` akougkas.io, "Serving Qwen3.8-27B on a Radeon AI PRO R9700 is not a one-liner" (2026-09-08; ROCm version not a lever on gfx1201, MTP speculative decoding 27→46 t/s): https://akougkas.io/journal/2026/serving-qwen38-27b-on-a-radeon-ai-pro-r9700/
- ROCm 10.2.0 Windows Adrenalin 26.11.2 / Windows 11 25H2 pairing is from the compatibility matrix fetched above; the Windows support-matrix page for Radeon 7.2.1 was only seen as a snippet: https://rocm.docs.amd.com/projects/radeon-ryzen/en/docs-7.1/docs/compatibility/compatibilityrad/windows/windows_compatibility.html
- AMD Radeon Software for Linux 25.10.1 with ROCm 6.4.1 release note (RX 9070 XT in "New Product Support", 2025-05-20): https://www.amd.com/en/resources/support-articles/release-notes/RN-AMDGPU-UNIFIED-LINUX-25-10-1-ROCM-6-4-1.html
- ROCm GitHub issue #4485, comment confirming "ROCm on WSL is still on the 6.3.4 release which does not have support for the 9000 series GPUs" at the time of 6.4.1 (i.e. WSL support for gfx1201 came later, with ROCDXG/7.2.1): https://github.com/ROCm/ROCm/issues/4485

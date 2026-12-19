# SolidCraft (solidcraft.io) — primary-source research report

Research date: **2026-12-19** (Europe/Copenhagen). Current release at research time: **v0.68.0, released December 19, 2026**.
Scope: SolidCraft as a dependency of a Nix flake + local tool-storage workflow on WSL2 NixOS (Windows 11 host, AMD RX 9070 XT, 16 GB VRAM).

Sources used are primary: `solidcraft.io` (`/`, `/download/`, `/mcp/`, `/features/`, `/docs/`, `/licenses/`, `/privacy/`, `/developers/`, `/llms.txt`), `docs.solidcraft.io` (intro, getting-started, mcp, files, troubleshooting, nix, agent-chat, privacy, render-backends), the GitHub repo `tangency-labs/solidcraft` (README, LICENSE-*, LICENSE-BRAND, DISCLAIMER, `flake.nix`, `docs/mcp.md`, `docs/agent-chat.md`, `docs/nix.md`, `docs/downloads.md`, `docs/compatibility.md`, `docs/control-protocol.md`, `docs/features.md`, `docs/privacy.md`, `docs/building.md`, `docs/scripts.md`, `docs/python-api.md`, release tag v0.68.0 assets and `SHA256SUMS.txt`), and the project's own benchmark issue #4851 / its comments.

Extraction note: none of the solidcraft.io or docs.solidcraft.io pages were empty or blocked. The site is served server-rendered; the download page's per-package "Verification & package details" blocks were present as text (the SHA-256 values there are labelled "from GitHub release metadata"). The authoritative checksum list is `SHA256SUMS.txt` in the release, which I downloaded directly.

---

## TL;DR for the flake decision

- **Open source, permissively dual-licensed**: "MIT OR Apache-2.0, at your option". Public repo `github.com/tangency-labs/solidcraft`. Brand assets/icon artwork have a separate, restrictive **SolidCraft Brand Licence** (`LicenseRef-SolidCraft-Brand`). Geometry kernel **SolidCore** is a separate Apache-2.0 repo (`tangency-labs/solidcore`).
- **Upstream ships its own `flake.nix`** (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin`) with `packages.solidcraft` (app + `solidcraft-cli`), `devShells.default`, `devShells.rust`, apps `solidcraft` and `cli`. It explicitly explains the Linux `LD_LIBRARY_PATH` wrapper, `/run/opengl-driver`, `hardware.graphics.enable`, and nixGL for non-NixOS. There is no NixOS module or systemd service in the repo — just the package/shell.
- **Linux is fully supported** with AppImage, .deb, .rpm, Arch `pkg.tar.zst`, Flatpak, Snap, tar.gz (x86_64 and aarch64) plus a CLI-only tar.gz; glibc 2.35+; FreeBSD tarball. Graphics: **Vulkan or OpenGL** on Linux (wgpu), X11/XWayland or Wayland; software fallback (`llvmpipe`/`lavapipe`).
- **MCP is built in**, but the server is the CLI half of the same binary: `solidcraft-cli mcp` (stdio, JSON-RPC 2.0), optional `--http 127.0.0.1:PORT` Streamable HTTP on `/mcp` (loopback only, mandatory bearer token, POST/DELETE only, no SSE push), or bridged to the running desktop app over its control channel (`127.0.0.1:27878`, per-launch token file). No account, no OAuth, no cloud dependency.
- **No pricing page exists** (solidcraft.io/pricing/ → 404). Free; no accounts; no paid tier documented. Default network traffic: update check + anonymous usage telemetry (opt-in from 0.47, off via `DO_NOT_TRACK=1` or `SOLIDCRAFT_NO_TELEMETRY=1`).
- **The in-app Assistant does not ship a model.** It drives (a) ACP coding agents installed on the machine (Claude Code, Codex, OpenCode, Mistral Vibe, XAI Grok, Google Antigravity, …) or (b) any OpenAI- or Anthropic-compatible endpoint (Ollama, LM Studio, OpenRouter, DeepSeek, Qwen, …). Requirement: **native tool calling**. Project benchmark issue #4851 recommends local models per VRAM tier (Muse Glimmer 30B at ~16 GB; Qwen3.8 27B above 16 GB; gemma4:latest 7.5B at ~8 GB), and comment-level OpenRouter results put `deepseek/deepseek-v4.1-flash`, `qwen/qwen4-max`, `z-ai/glm-5.3-flash` at 11–12/11–12.
- **Browser app runs fully client-side** (WASM, WebGPU or WebGL2), saves to the browser's private file storage (needs HTTPS or localhost), works offline after first visit, needs no account; self-hostable via `ghcr.io/tangency-labs/solidcraft-web` (nginx, static) or the `solidcraft-web-0.68.0.zip` release asset.
- **WSLg is not mentioned anywhere in SolidCraft's docs or tracked issues that I found.** It is a native Linux GUI app that selects XWayland whenever `DISPLAY` is set; it would therefore take the X11 path under WSLg and need a working Vulkan or OpenGL driver inside the distro. The documented, GPU-independent path for WSL2 is the **headless CLI / headless MCP** (`solidcraft-cli mcp --headless`), which opens no window; or run the app on Windows and let an agent inside WSL drive it (documented under "An agent inside WSL (Windows)").

---

## 1. Is SolidCraft open source? Licence? Where is the source?

**Yes — open source, dual-licensed MIT OR Apache-2.0.**

Exact wording:

- README (`github.com/tangency-labs/solidcraft`, main):
  > "## Licence
  > MIT OR Apache-2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
  > The SolidCraft name, logo and icon artwork are licensed separately under [LICENSE-BRAND](LICENSE-BRAND);
  > [ATTRIBUTION.md](ATTRIBUTION.md) lists the licence of every asset file.
  > SolidCraft is independent and not affiliated with, sponsored by or endorsed by any other CAD vendor."
- Docs intro (`docs.solidcraft.io/`):
  > "SolidCraft is an open-source parametric 3D CAD application written in pure Rust." … "SolidCraft is licensed MIT OR Apache-2.0."
- `solidcraft.io/licenses/`:
  > "SolidCraft is licensed under MIT OR Apache-2.0, at your option."
- `LICENSE-MIT`:
  > "MIT License
  > Copyright (c) 2026 SolidCraft contributors"
- `LICENSE-APACHE`: stock Apache License 2.0 text (no copyright line filled in; ends at "END OF TERMS AND CONDITIONS").
- `LICENSE-BRAND`:
  > "SolidCraft's code, including its user interface code, is open source under the MIT License or the Apache License 2.0 (LICENSE-MIT, LICENSE-APACHE). This licence covers something different: SolidCraft's branding and its artwork. Its SPDX identifier in this repository is LicenseRef-SolidCraft-Brand."
  It covers the SolidCraft name, logo, app icon and brand kit (`assets/branding`, `assets/icons/app`) plus the interface icon SVG masters; it permits reading/building/running/modifying as part of SolidCraft, contributing, and showing SolidCraft in reviews/teaching, but requires written permission to use the icon artwork in another program, to distribute the brand material other than as part of SolidCraft, or to distribute a fork under the SolidCraft name/logo/app icon.
- `flake.nix` `meta.license = with pkgs.lib.licenses; [ mit asl20 ];`
- GitHub's own repo sidebar (as extracted from the repo page) says "Public, Apache License 2.0" — that is GitHub's single-licence detection; the project's own statement is the dual "MIT OR Apache-2.0, at your option".

**Source location**

- Main repo: `https://github.com/tangency-labs/solidcraft` (public; default branch `main`; repo page at research time showed "Created: 2026-10-07", "Releases: 152", "Tags: 157").
- Kernel: `https://github.com/tangency-labs/solidcore` — `solidcraft.io/licenses/`: "SolidCore is an independent Rust port of NVIDIA's SMLib from USD BRep. It is licensed under Apache-2.0 and retains upstream notices." Live progress reports at `https://tangency-labs.github.io/solidcore/`.
- Website source: `https://github.com/tangency-labs/website` (its own MIT licence).
- **Naming/URL churn to watch when pinning:** the project was first called **SolveCraft** (`docs/compatibility.md`: "SolidCraft was first called SolveCraft. That name is gone: there is no `solvecraft-cli`, no `SOLVECRAFT_*` variable, no `.solvecraft` file association…"). Many docs/links still point at the **old GitHub org `github.com/bherbruck/solidcraft`** (the flake's `meta.homepage` is `https://github.com/bherbruck/solidcraft`; `docs/nix.md` says `nix run github:bherbruck/solidcraft#solidcraft`). The current canonical URLs are `tangency-labs/solidcraft`; use those explicitly so a redirect does not become a surprise. The app ID changed from `ai.storyteller.solidcraft` to `io.tangencylabs.solidcraft` in 0.42, and old `.solidcraft` designs still open.
- Nothing proprietary is documented. Third-party components are listed in `THIRD-PARTY-LICENSES.txt` / `ATTRIBUTION.md`; plugins are WebAssembly components (experimental interface).

**Disclaimer** (`DISCLAIMER.md`): files are provided "as is", without warranty; "Tangency Labs and the contributors are not liable for any claim, damage, loss or other liability…"; "This disclaimer adds to the warranty and liability terms of the licence the files are distributed under. It does not restrict any right that licence grants; where the two differ, the licence governs."

---

## 2. Desktop distribution per OS, formats, version, checksums, Linux runtime, WSLg

### 2.1 Release

- Version: **v0.68.0**, released **December 19, 2026** (release tag `v0.68.0`, commit `97d97b0…`).
- Download page (`solidcraft.io/download/`): "30 packages across all platforms"; "Every installer and package for the current release is listed below as a direct link."
- Release notes: `https://github.com/tangency-labs/solidcraft/releases/tag/v0.68.0`
- Checksums: `https://github.com/tangency-labs/solidcraft/releases/download/v0.68.0/SHA256SUMS.txt` (61 entries, versioned + unversioned duplicates)
- Early access: "Download early access … No early access build right now."
- Download page caveat: "A checksum is not a publisher signature." Per-package "Signing: not independently verified."
- Code signing (`docs/downloads.md`): macOS releases signed with Apple Developer ID and notarized; **Windows is not signed yet** ("If SmartScreen warns you, choose More info, then Run anyway"; Windows signing through SignPath Foundation "is being set up"); "Linux and the other packages are not signed."

### 2.2 Packages (v0.68.0). Base URL for all: `https://github.com/tangency-labs/solidcraft/releases/download/v0.68.0/`

**Windows**

| File | Size | SHA-256 |
|---|---|---|
| `solidcraft-0.68.0-windows-x64.msi` (installer, recommended) | 155.3 MiB | `28b32b9ad1c3a3e86c69e9ee4170fe155d8afef0e15fd348bd811ddc1003d2f4` |
| `solidcraft-0.68.0-windows-x64-portable.zip` | 205.7 MiB | `333e18d60e1cbb1d72b1a829e3f4b9c598e88913e0b8089a121ae1570a8b2e7d` |
| `solidcraft-cli-0.68.0-windows-x64.zip` (CLI only) | 163.8 MiB | `d10d944ec08a6bae6d1cb1483c73846a2b4b10a828781780f19e7843dee9494f` |
| `solidcraft-0.68.0-windows-arm64.msi` | 138.4 MiB | `80e4d522ea9676238b8a6e4c2228a4bd7f542697ff6616948df5f422f2cc35c3` |
| `solidcraft-0.68.0-windows-arm64-portable.zip` | 187.3 MiB | `22233d60b425814a650b568f2f1fe95f5c7aac95ac819f7e366af3520c0a3c36` |
| `solidcraft-cli-0.68.0-windows-arm64.zip` | 148.0 MiB | `a575f1519da98f86e1586b4d070b2d5d0e1972b3f0630d70dc1e65758a5b5aa6` |
| `solidcraft-0.68.0-windows-x86.msi` (32-bit) | 140.5 MiB | `b9c83fc4b6b4c46eb2ab5a0b10077f1ea41aef5967b94e8914a9199b3a90444f` |
| `solidcraft-0.68.0-windows-x86-portable.zip` | 181.2 MiB | `ed03a713c5f1a3d60f3f1488d2d587ad7f9968a9c21e4e03ef8a6c2cd0eddedc` |
| `solidcraft-cli-0.68.0-windows-x86.zip` | 143.0 MiB | `3297024b02f5f6bd13e2dcb32b489b41dbb87e6f058bac7a5b72593fb5bded2d` |

Also in the release: `solidcraft-0.68.0-windows-policy-templates.zip` (Group Policy/Intune templates for managed deployment) and `.pdb.zip` debug symbols. Installer defaults: `C:\Program Files\SolidCraft\` with `solidcraft.exe` and `solidcraft-cli.exe` beside it (MSI adds that folder to PATH); MSI also supports "Install just for me" into `%LocalAppData%\Programs\SolidCraft`.

**macOS**

| File | Size | SHA-256 |
|---|---|---|
| `solidcraft-0.68.0-macos-aarch64.dmg` | 137.2 MiB | `5a7f5f14bebb8627fb03974bef64ba39d3080380b369a251feb53750d50f13a8` |
| `solidcraft-0.68.0-macos-x86_64.dmg` | 160.0 MiB | `eb19e07ab4c083f5226705e31e81cdea1edcfcc258c2fe7fe9d02efc1f163c05` |
| `solidcraft-0.68.0-macos-universal.dmg` | 294.7 MiB | `2f1fdf4069708cfd3f762c99edf88488d906ff494452a3d6393a0741c091562b` |
| `solidcraft-cli-0.68.0-macos-aarch64.zip` | 136.0 MiB | `602c8619918b3b72e3aa7ec4f954a66225a05166e083313bd70944c2b0e92a3c` |
| `solidcraft-cli-0.68.0-macos-x86_64.zip` | 152.0 MiB | `bab4cb4ed1585d38a64dbdd52b3294929572fb4d9a66ffdeb61c599ea2fa54c5` |

Homebrew: `brew install --cask tangency-labs/tap/solidcraft`. macOS requires Metal (wgpu); no library wrapper needed.

**Linux (x86_64)**

| File | Size | SHA-256 |
|---|---|---|
| `solidcraft-0.68.0-linux-x86_64.AppImage` | 187.0 MiB | `3e7f92982ee91febe215a12313362f5d113a2601ed0f09aa13f6c016ad5039e3` |
| `solidcraft-0.68.0-linux-x86_64.deb` | 180.7 MiB | `58eea994ff78f16b3d691efd35e8a0610ad7f1ae2f85c2eda265d1e5ceb2f0cb` |
| `solidcraft-0.68.0-linux-x86_64.rpm` | 180.7 MiB | `a804937ca71ab7054af9ac4e3e9688ca7615000282075a3ec2ce17d2635fb36d` |
| `solidcraft-0.68.0-linux-x86_64.flatpak` | 128.9 MiB | `572aded9d6c37273effbca85a3fb239a8a88401d265a99cf06d53c6563f6c17a` |
| `solidcraft-0.68.0-linux-x86_64.snap` | 220.8 MiB | `8e7145a02ea76fbecef3e90e0e5a8cb48f84f9ee756eb07fdd56c1122553c13d` |
| `solidcraft-0.68.0-linux-x86_64.tar.gz` | 205.5 MiB | `b85643bf1b23c2edb812544aba764ee71f6fb446583af8f43a4d0ee43708e7a7` |
| `solidcraft-0.68.0-linux-x86_64.pkg.tar.zst` (Arch) | 139 MB | `2f1f507b376dc8cc08ed2751713d9ab4e953d6122b23f1290a6fd170bdf2580b` |
| `solidcraft-cli-0.68.0-linux-x86_64.tar.gz` (CLI only) | 152.5 MiB | `84ed8fd2a6be37b5229dd54c8ce30a36759a6752ed6f496594a99c52fe27056c` |
| …AppImage `.zsync` (delta updates) | — | `e35d7e0b361156246c42518b9dce86cf7c4781d0dc6aab0e874f45873547e045` |

**Linux (aarch64)**

| File | Size | SHA-256 |
|---|---|---|
| `solidcraft-0.68.0-linux-aarch64.AppImage` | 173.9 MiB | `92147ba78089955c366a68be74896513b332566269e5b6e268505b9543804df9` |
| `solidcraft-0.68.0-linux-aarch64.deb` | 155 MB | `0eb632cdf07e10eada17cc693720c3152d503aff519108534d00a005df702803` |
| `solidcraft-0.68.0-linux-aarch64.rpm` | 155 MB | `1c55f1c9d819bd878533e14b26b284177e17ac0bfdefeca3e66308bc638634bd` |
| `solidcraft-0.68.0-linux-aarch64.flatpak` | 112 MB | `33c48a257c0de713a7985d456d774e62a54f7b6b247bccc664aec05ade67d90c` |
| `solidcraft-0.68.0-linux-aarch64.snap` | 205 MB | `2fdd4264d9fd563eb00b0455ebe482806cf5a2793516b4e02a60a38bbb888b6a` |
| `solidcraft-0.68.0-linux-aarch64.pkg.tar.zst` | 129 MB | `e004c07028f6dcefef7c6efdb61765fe8a87f0e44f8071a3a3d9bf0b9048e2be` |
| `solidcraft-0.68.0-linux-aarch64.tar.gz` | — | `427da26d9cfd26035f796d048d81951b2f56f436bff1620d8b242de19378bc86` |
| `solidcraft-cli-0.68.0-linux-aarch64.tar.gz` | 138 MB | `7c631c4fa72c50b7dddd14617aae9885c68c980a8091b1a59ef1ca938096466a` |

**FreeBSD x86_64**: `solidcraft-0.68.0-freebsd-x86_64.tar.gz` (204.1 MiB, `51d775cd8c693d6100ef2977099edba073599c38df65c3be35d1c5b9572c9cf6`) and `solidcraft-cli-0.68.0-freebsd-x86_64.tar.gz` (`ccae50e983d97fdd12e08fed830bd13f7a01499ae75e7ba554534ff080d3db63`).

**Web (static build, for self-hosting)**: `solidcraft-web-0.68.0.zip` (106 MB, `4e26450dbf7bd565e1c54c09cfb153b0c1f7db1e071248c60e2f1d66ead033aa`), and Docker image `ghcr.io/tangency-labs/solidcraft-web` (`latest`, `0.14.0`/`0.14`, `edge`; linux x86_64 + arm64; nginx on port 8080).

**Python wheel in the release**: `solidcraft-0.68.0-py3-none-any.whl` (`42402b2f6dd10700c421e5aafd8828b881e9e824abf28419b834f76e03b41503`) — also published as `solidcraft` on PyPI (`uvx solidcraft mcp` / `pip install solidcraft`).

The release/EOL companion files also include `SHA256SUMS.txt` (61 lines; versioned names `solidcraft-0.68.0-…` plus unversioned aliases `solidcraft-…` used by the `releases/latest/download/…` links), and `.zsync` files for the AppImages.

### 2.3 Installation channels on Linux

- **AppImage**: `chmod +x`, run. Uses the **static AppImage runtime** (AppImageLauncher 2.x cannot start it; update to 3.0.0-beta-3+ or remove). First run adds a desktop entry + icons under `~/.local/share` (`applications/io.tangencylabs.solidcraft.desktop`) and writes a `~/.local/bin/solidcraft-cli` wrapper. Opt out: `~/.local/share/solidcraft/no-desktop-integration` or `SOLIDCRAFT_NO_DESKTOP_INTEGRATION=1`.
- **apt repository** (Debian/Ubuntu/Mint/Pop!_OS; x86-64 and arm64; **glibc 2.35 or newer: Ubuntu 22.04, Debian 12+**):
  ```
  sudo apt install -y curl gpg
  curl -fsSL https://apt.solidcraft.io/solidcraft.gpg | sudo gpg --dearmor --yes -o /usr/share/keyrings/solidcraft.gpg
  echo "deb [signed-by=/usr/share/keyrings/solidcraft.gpg] https://apt.solidcraft.io stable main" | sudo tee /etc/apt/sources.list.d/solidcraft.list
  sudo apt update && sudo apt install solidcraft
  ```
  Key fingerprint `351D F6E7 4FC0 7720 4207 6E3C FD26 3F95 FCB8 C01A`; `stable` or `beta` suites; older versions installable with `apt install solidcraft=<version>`.
- **Flatpak**: `flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo` then `flatpak remote-add --user --if-not-exists solidcraft https://docs.solidcraft.io/flatpak/solidcraft.flatpakrepo` and `flatpak install --user solidcraft io.tangencylabs.solidcraft`; or `flatpak install --user ./solidcraft-<version>-linux-<arch>.flatpak`. App ID **`io.tangencylabs.solidcraft`**. CLI inside: `flatpak run --command=solidcraft-cli io.tangencylabs.solidcraft`. Flatpak sandbox: no host slicer access; file chooser portal; needs the Freedesktop runtime from Flathub.
- **Snap**: `sudo snap install --dangerous ./solidcraft-linux-x86_64.snap` (no store signature, no auto-updates); CLI inside the snap is `solidcraft.cli`; home folder access (not hidden folders), `sudo snap connect solidcraft:removable-media` for USB.
- **Arch**: `sudo pacman -U solidcraft-<version>-linux-x86_64.pkg.tar.zst`.
- **tar.gz**: contains `bin/solidcraft`, `bin/solidcraft-cli`.
- **Nix**: see §8.

### 2.4 Linux runtime / graphics requirements (exact)

- Troubleshooting doc (`docs/book/src/guide/troubleshooting.md`):
  > "SolidCraft needs Direct3D 12 or Vulkan on Windows, Metal on macOS, and **Vulkan or OpenGL on Linux**. Without a graphics driver it falls back to the system's software renderer (WARP on Windows, llvmpipe or lavapipe on Linux), which is slow but works."
- `docs/nix.md`:
  > "The app wrapper includes Wayland, X11, xkbcommon, EGL, Vulkan-loader and D-Bus libraries. It exposes `/run/opengl-driver/lib` and `/run/opengl-driver/share` so NixOS's graphics drivers and Vulkan manifests are discoverable. Enable `hardware.graphics.enable = true` on NixOS and keep the system's driver stack consistent with the compositor. File pickers also need a working session D-Bus and the desktop's `xdg-desktop-portal` service."
- `flake.nix` comments (the most precise statement of what the Linux binary dlopens/links):
  > "winit opens the window by dlopen'ing the Wayland client libraries, wgpu renders through the EGL loader (libEGL.so.1), and rfd's file dialogs reach xdg-desktop-portal through libdbus-1"
  > runtime libs: `wayland libxkbcommon libglvnd vulkan-loader dbus` + `libx11 libxcursor libxi libxrandr libxrender libxext libxcb`; plus `zenity` fallback after the portal; Mesa drivers and EGL vendor / Vulkan ICD descriptions come from the **system** in `/run/opengl-driver` (i.e. `hardware.graphics.enable`), not from the wrapper.
  > "winit runs through XWayland" when `DISPLAY` is set and `SOLIDCRAFT_WAYLAND` is unset; "The Wayland ones are for `SOLIDCRAFT_WAYLAND=1`, and both are needed under `xvfb-run` on a machine with no display at all."
- Window system selection (`docs/nix.md`, control-protocol): on Linux `window_system` is `auto` by default — **XWayland whenever an X display is available** (only X11 supports dragging files from a file manager), **native Wayland on niri and Hyprland** (detected from `XDG_CURRENT_DESKTOP` with a Wayland socket present). Overrides: Preferences › Graphics › Window system, `SOLIDCRAFT_WAYLAND=1` (always native Wayland) / `=0` (XWayland whenever an X display exists). `--control` sets `graphics_backend` (`auto` default; Linux: `vulkan`, `gl`; Windows: `dx12`, `vulkan`, `gl`; macOS: `metal`).
- `WGPU_BACKEND=vulkan` forces the Vulkan backend for diagnosis. OpenGL rendering uses **1× anti-aliasing** (avoids a multisampled black-frame failure); Vulkan keeps the requested sample count.
- 10-bit Linux displays: some offer only `A2R10G10B10_UNORM_PACK32`, which wgpu 30 does not know → window may fail to open ("not tested yet; setting display to 8-bit colour may let SolidCraft start").
- Headless CLI (`solidcraft-cli`, `--cli`): no window and **no graphics libraries loaded**; `snapshot`/`screenshot` still draws: "a machine without a GPU uses a software one (Mesa's **lavapipe** on Linux, WARP on Windows), and with neither … the **CPU rasterizer** draws it"; `SOLIDCRAFT_GPU=auto|hardware|software|cpu`; `solidcraft-cli gpu` lists adapters and the tier a snapshot would use.
- **AMD RX 9070 XT (16 GB, RDNA4, Vulkan-capable on both Windows and Linux)** is well inside the supported graphics path: on Linux via Mesa RADV (Vulkan) or radeonsi (OpenGL); on Windows via Vulkan (preferred, also required for GPU path tracing) or Direct3D 12. Note: GPU **path tracing** on Windows needs a Vulkan session ("SolidCraft does not load Vulkan behind a Direct3D 12 window"); Vulkan enables GPU path tracing when the device supports it.
- Linux package baseline: **glibc ≥ 2.35**, a working D-Bus session and `xdg-desktop-portal` for file dialogs.

### 2.5 Can it run in WSLg?

**Not documented.** Nothing in solidcraft.io, docs.solidcraft.io, the repo docs, or GitHub issues I searched (GitHub issue search for "WSLg" returned 14 items, none about running the app under WSLg) addresses WSLg or running the GUI inside WSL2. What the documented facts imply:

- SolidCraft is a native Linux GUI binary (winit + wgpu + egui). Under WSLg the distro sees an X display (`DISPLAY` set), so the documented `auto` rule routes it through **XWayland/X11** — which is the path SolidCraft prefers anyway.
- It then needs either a **Vulkan ICD** or an **EGL/OpenGL** stack that wgpu can use inside the WSL distro. WSLg's standard images ship Mesa built for the WSL virtual GPU (d3d12), but this is not something SolidCraft documents or tests, and on **NixOS-WSL** the Nix store's Mesa plus `/run/opengl-driver` (from `hardware.graphics.enable`) must be the thing the binary finds; the upstream flake comment says the drivers "come from the system in `/run/opengl-driver` … since that is the driver stack the compositor runs on", and there is no compositor inside a WSL2 distro. Expect to validate this; if no usable adapter is found, SolidCraft falls back to llvmpipe/lavapipe (slow) and, failing that, the software renderer.
- The **documented, safe WSL2 path** is the **headless CLI/MCP** — the CLI-only packages are explicitly "for servers and CI", the CLI "runs … with no window and no graphics", headless MCP "runs in-process with no GUI", and screenshots degrade GPU → software (lavapipe) → CPU rasterizer with a `renderer` field saying which was used.
- The docs do document one WSL integration: **"An agent inside WSL (Windows)"** (`docs/agent-chat.md`). A coding agent installed in WSL is added to the desktop Assistant as a custom command (`wsl.exe -d Ubuntu -e bash -lc claude-agent-acp`); SolidCraft converts the working folder and the `solidcraft-app` MCP server program path to their WSL form (`C:\Users\…` → `/mnt/c/Users/…`); "The server itself still runs on Windows and reaches the app at `127.0.0.1`, so this works with WSL's default networking." That is the pattern to consider for "SolidCraft on Windows + agent in WSL2 NixOS", as long as WSL's default networking (`/mnt` automount) is kept.

---

## 3. Pricing / licence terms for personal and hobby use

- **No pricing page**: `https://solidcraft.io/pricing/` returns "Page not found". No paid tier, subscription, seat licence, or "Pro" edition is documented anywhere on the site, docs, README or releases. `llms.txt`: "SolidCraft is **free**, open-source parametric 3D CAD…". `solidcraft.io/developers/`: "SolidCraft is open source and written in Rust."
- **No accounts**: `solidcraft.io/privacy/`: "SolidCraft has no accounts. Your designs stay on your computer unless you share them yourself." The website "has no accounts, forms, advertising, or analytics scripts, and it sets no cookies."
- **Licence terms**: MIT OR Apache-2.0 at your option — permits personal, hobby, commercial, educational use, modification and redistribution, with the usual condition of keeping copyright/licence notices (MIT) / NOTICE and licence copy (Apache-2.0). Choose Apache-2.0 if you want its express patent grant. No separate non-commercial or hobby restriction exists in the code licence.
- **What is restricted**: the SolidCraft name, logo, app icon and interface icon masters under the **SolidCraft Brand Licence** (see §1). Redistributing a fork under the SolidCraft name/logo needs written permission; running your own build for yourself does not.
- **No warranty / liability / indemnity** (`DISCLAIMER.md`): "A qualified person must check [results] before anyone relies on them for a design, manufacturing or safety decision."
- **Network behaviour** (privacy page + `docs/privacy.md`): desktop release builds send (1) an update check via the GitHub API at start and once a day (`SOLIDCRAFT_UPDATE_CHECK=0` or org policy `CheckForUpdates`; builds you compile yourself, the Flatpak, and the web app never check) and (2) anonymous daily usage statistics — from 0.47 counted only after pressing OK on a first-start notice (`DO_NOT_TRACK=1` or `SOLIDCRAFT_NO_TELEMETRY=1` or org policy `UsageStatistics`; a build with `--no-default-features` minus `usage-stats` contains no telemetry code/endpoint). Reports hold an install ID, OS/arch, active minutes, per-command counts and failure categories/timings — "Never sent: command parameters, design or file names, paths, geometry, sketches, text you type, plugin data, your name, account or email, hardware ids, locale or settings." Endpoint `https://metrics.solidcraft.io/v1/report`. For a locked-down flake setup: `DO_NOT_TRACK=1` (and/or build without `usage-stats`).
- **Managed deployment**: org policy via Windows registry/ADMX/Intune templates, macOS configuration profile, `/etc/solidcraft/policy.json` on Linux/FreeBSD (`docs/book/src/guide/managed-deployment.md`, 23.6 KB).

---

## 4. MCP server

### 4.1 What it is / where it runs

- Built into the product, not a separate bridge: `docs/mcp.md` — "There is one program. The SolidCraft app is also the command-line tool: started with `--cli` first (`solidcraft --cli mcp`, `SolidCraft --cli run …` on macOS) it runs the CLI with no window and no graphics. Each package ships `solidcraft-cli` beside the app as a small launcher that starts the app that way." The release also has standalone CLI-only packages (`solidcraft-cli-<version>-<platform>`) "for servers and CI". The architecture doc lists an `mcp` crate and a shared `mcp-server` crate among the L5 layers.
- Protocol: "SolidCraft speaks the Model Context Protocol over stdio (JSON-RPC 2.0, one message per line; protocol revisions 2025-06-18, 2025-03-26 and 2024-11-05). An agent models exactly like a person does: every tool runs engine commands, the same ones the toolbar, palette, scripts and control channel use, and never opens a dialog."
- **Three modes** (`docs/mcp.md` table):

| Mode | Command | Behaviour |
|---|---|---|
| **Auto (default)** | `uvx solidcraft mcp` or `solidcraft-cli mcp` | Bridges to the running desktop app if **Preferences → Assistant → Agents through MCP → Let AI agents connect** is on; otherwise starts a headless session and upgrades to the app on the next call as long as no design work has happened yet. |
| **Bridged (explicit)** | `solidcraft-cli mcp --connect 127.0.0.1:7878` | Drives a specific desktop window (`solidcraft --control 7878`); supports window screenshots, selection context, desktop-app management tools, the six `assistant_*` tools. |
| **Headless** | `solidcraft-cli mcp --headless` (or `--in part.sc`) | In-process design session, no GUI; for CI / batch / machines without a desktop; `--structured` for programmatic clients, `--render-gpu` for headless GPU render jobs. |

- `uvx solidcraft mcp` needs nothing installed: the PyPI `solidcraft` wheel carries `solidcraft-cli` on Linux (x86_64, aarch64), macOS and Windows; elsewhere it finds `solidcraft-cli` on PATH or via `SOLIDCRAFT_CLI`. `uvx solidcraft <args>` ≡ `solidcraft-cli <args>`.

### 4.2 Ports, transports, authentication

- **stdio (default)**: no authentication; stdin/stdout only, errors on stderr. "stdout carries only protocol messages". Bridged mode's screenshots go via a temp file, so app and server must be on the same machine.
- **Streamable HTTP (`--http <addr>`)**: "serves the standard MCP Streamable HTTP transport on `/mcp` so multiple local MCP clients … can share **one** persistent warm SolidCraft session in RAM".
  - Bind: **loopback only** — `127.0.0.1:PORT`, `127.0.0.1:0` (ephemeral), `[::1]:PORT`, `localhost:PORT`; `0.0.0.0`, `[::]`, LAN IPs refused at startup.
  - Auth: **mandatory `Authorization: Bearer <token>`** on every request (constant-time check; missing/wrong → `401`). Token from `--http-token-file FILE` or `SOLIDCRAFT_MCP_TOKEN` ("preferred over command-line arguments"); otherwise a generated token written into the `--http-info-file` JSON (`{"url": "http://127.0.0.1:<port>/mcp", "token": "...", "pid": ...}`); generated tokens are never printed to stderr.
  - Transport details: `POST /mcp` JSON-RPC (≤ 16 MiB); `initialize` returns an `Mcp-Session-Id` header that later requests must send; `DELETE /mcp` with `Mcp-Session-Id` closes that client's session (`204`); `GET /mcp` → `405 Method Not Allowed` ("this server does not push unsolicited server-initiated SSE streams") — so it is **HTTP POST, not SSE**. DNS-rebinding protection: non-loopback `Host`/`Origin` → `403`. Concurrent HTTP requests are serialised FIFO on the shared session. `--http-session-designs` gives each `initialize` its own blank design.
  - Example: `solidcraft-cli mcp --http 127.0.0.1:8765 --http-info-file ~/.cache/solidcraft-mcp.json --in assembly.sc --render-gpu`
- **Desktop control channel (for bridged mode)**: "The desktop app opens its control channel on **`127.0.0.1:27878`** (or the next free port when that one is taken) when Preferences > Assistant > Agents through MCP > 'Let AI agents connect' is on. It is **off for a new install**; the setting and its port take effect at once. It is reachable from this computer only, and every connection must show the token made fresh for that launch, readable only by your user account." `--control PORT` and `SOLIDCRAFT_CONTROL_PORT` still choose the port and apply even when the setting is off. The app writes the port to `control/current.port` in its data folder; `solidcraft-cli mcp` with no arguments reads it. Protocol: newline-delimited JSON over TCP; first request carries `"token"` (256-bit hex, constant-time compare); token files: Linux `$XDG_DATA_HOME/solidcraft/control/PORT.token` (`~/.local/share/solidcraft/control/`), macOS `~/Library/Application Support/SolidCraft/control/`, Windows `%LOCALAPPDATA%\SolidCraft\control\`; folder 0700, file 0600; `SOLIDCRAFT_CONTROL_DIR` moves it; `SOLIDCRAFT_CONTROL_TOKEN` (≥32 hex chars) overrides. 16 concurrent connections max. Docs commonly pass `--control 7878` as a fixed-port example; **27878 is the default**.
- **In-app Agent chat** does not use your external client: "The in-app agent chat starts the app's own program with `--cli` as its agent's MCP server" (server name `solidcraft-app`), with "a random per-launch token in a file only you can read, which never passes through the agent." External clients cannot reach that internal server; they use the control channel instead.
- No OAuth, no user accounts, no remote/multi-user operation. Everything is local-machine only by design.

### 4.3 Enabling and configuring

- Quickest: **Help > Connect AI assistants…** in the app, or `solidcraft-cli mcp setup [--dry-run] [--client NAME] [--live]` (`mcp install` is an alias). It writes a `solidcraft` entry into each detected client with the full path of the `solidcraft-cli` launcher. Supported `--client` values: `opencode`, `claude-desktop`, `claude-code`, `cursor`, `codex`, `gemini`, `copilot`, `windsurf`, `zed`, `vscode`, `muse`. It edits atomically, keeps `<name>.bak`, leaves a file that doesn't parse alone. `--live` also adds `solidcraft-live` bridging to the open app (port 7878 in that example). The app also does this automatically at start-up unless **Preferences > Assistant > Add SolidCraft to AI apps** is unticked.
- Config snippets from the docs:

```json
// any MCP client over stdio, nothing installed (uvx / PyPI)
{ "mcpServers": { "solidcraft": { "command": "uvx", "args": ["solidcraft", "mcp"] } } }
```
```json
// Claude Code / generic stdio with the CLI on PATH
{ "mcpServers": { "solidcraft": { "command": "solidcraft-cli", "args": ["mcp"] } } }
```
```json
// bridged (live window) — Claude Desktop example
{ "mcpServers": { "solidcraft": { "command": "/path/to/solidcraft-cli", "args": ["mcp", "--connect", "127.0.0.1:7878"] } } }
```
```json
// Windows, both servers, with an allowed folder
{ "mcpServers": {
    "solidcraft":      { "command": "C:\\Program Files\\SolidCraft\\solidcraft-cli.exe", "args": ["mcp", "--allow-path", "C:\\Users\\NAME\\SolidCraft-Agent"] },
    "solidcraft-live": { "command": "C:\\Program Files\\SolidCraft\\solidcraft-cli.exe", "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "C:\\Users\\NAME\\SolidCraft-Agent"] }
} }
```
```json
// OpenCode
{ "mcp": { "solidcraft": { "type": "local", "command": ["/path/to/solidcraft-cli", "mcp"], "enabled": true } } }
```
- Claude Code one-liner: `claude mcp add solidcraft -- solidcraft-cli mcp` (or `-- uvx solidcraft mcp`).
- Useful flags: `--allow-path DIR` (repeatable; must exist), `--require-allow-path`, `--allow-any-path`, `--param-check off|warn|strict`, `--compact`, `--structured`, `--all-tools`, `--step-mode`, `--step-log FILE`, `--in part.sc`, `--token`, `--render-gpu`.

### 4.4 Tools

Default tool list (`solidcraft-cli mcp`) is deliberately small — "**nine tools**: `find_commands` and `call_command`, which reach every command, and `batch`, `measure`, `inspect_design`, `body_topology`, `screenshot`, `skill_reference` and `pending` (when connected to the running desktop app for an external client, the six `assistant_*` tools are listed alongside them as well; headless sessions and the in-app Assistant omit them)." Every other tool still answers if called by name; `--all-tools` lists them all. "Measured with Claude Sonnet 5.5 in Claude Code, the core listing and its instructions cost about **6,800 tokens** against **18,900** for the full one."

Documented tools (`docs/mcp.md` "## Tools" table, 25 rows plus the `assistant_*` family):

| Category | Tools |
|---|---|
| Discover | `version`, `list_commands`, `describe_command`, `find_commands`, `call_command` |
| Model / edit | `execute` (any engine command with JSON params; `expect`, `delta`, `verbose`), `batch` (ordered steps, rollback, `dry_run`, `expect`, `report`, `timings`, `profile`, `coalesce_parameters`), `run_script` (TypeScript "code mode": one TS program with typed functions for every command; sandbox has no file/network/process/clock/random; `dry_run`; `engine.script_types`), `set_parameter`, `check_parameters` (try values via checkpoint/restore and report measure/cylinders/errors) |
| Inspect | `inspect_design` (parameters, timeline, bodies, sketches, joints, selection, undo depth, paging/limits), `measure` (areas, bbox, volumes/mass, picked faces/edges, hole spacing/patterns), `body_topology` (edges/faces, cylinders, normals), `compare_picture` (outline overlap with a reference PNG/JPEG) |
| View | `screenshot` (PNG; `view`, `camera`, `fit`, `path`, `width/height`, `source: window|model`, `grid`, `axes`, `labels: bodies`; headless uses a headless GPU device, else software/CPU with `renderer` reported), render jobs via `execute`: `render.preflight`, `render.start`, `render.status`, `render.cancel`, `render.export` |
| Files / history | `new_design`, `open` (`.sc`, `.solidcraft`, STEP, 3MF/STL, KiCad `.kicad_pcb`/`.kicad_pro`), `save` (`.sc` container or JSON; `also_export`), `export` (formats: `step, stp, iges, igs, 3mf, 3mf-tagged, stl, stla, obj, glb, usd, usda, usdc, usdz, 3dm, urdf, mjcf, sdf`; `quality/chord`, `writer`, `bodies`, OpenUSD options), `undo`, `redo`, `pending`, `cancel`, `running`, `crash_reports` |
| App management (bridged only) | `documents`, `quit_app`, `preferences`, `agent_cursor` |
| Delegate to in-app Assistant (bridged only) | `assistant_list`, `assistant_read`, `assistant_send`, `assistant_stop`, `assistant_reset`, `assistant_wait` |
| Skills | `skill_reference {skill, file?}` — bundled skills `solidcraft-modeling`, `solidcraft-sheetmetal`, `solidcraft-mechanisms`, `solidcraft-editing`, `solidcraft-checking`, `solidcraft-reporting` (also on disk in `skills/`; `solidcraft-cli skill …` prints them) |

Also exposed: **resources** `solidcraft://design`, `solidcraft://commands`; **templates** `solidcraft://body/{name}`, `solidcraft://sketch/{name}`, `solidcraft://feature/{id}`, `solidcraft://command/{id}`, `solidcraft://skill/{skill}/{file}`; **subscriptions** (`resources/subscribe`, `listChanged`); **prompts** `model-part`, `edit-design`, `check-parameters`, `diagnose-feature`, `assembly-clearance`; **completions**; **tool annotations** (`readOnlyHint`/`destructiveHint`) per tool. `batch` supports `dry_run: true` (runs then unconditionally rolls back via `edit.checkpoint`/`edit.restore_checkpoint`, refusing disk-writing steps) and `expect` checks. Quoted booleans (`"true"`/`"false"`) are accepted for boolean arguments.

### 4.5 Permissions / file access

Tools read/write/delete only inside the server's allowed folders: the open design's folder (if strictly inside home or temp, not hidden), folders the agent opened or saved a design in during the run, SolidCraft's recovery folder, the server's private scratch folder (`solidcraft-mcp-*` in temp; `screenshot` without `path` goes there), and every `--allow-path DIR` (full access, hidden files included). Paths are resolved before comparison (`..`/symlinks out refused). "The working folder the server was started in does not count by itself, so `~/.ssh`, `~/.aws`, `~/.bashrc` and other dotfiles are never in reach by default." `--allow-any-path` removes limits. Hard links inside an allowed folder remain reachable. Bridged, the server sends its folders with every request and the app enforces them.

---

## 5. File formats; scripting, headless, CLI, APIs

### 5.1 Formats (from `docs.solidcraft.io/guide/files.html`, the up-to-date table; README adds OpenUSD/FreeCAD/Rhino)

| Format | Read | Write |
|---|---|---|
| `.sc` (versioned container **or** plain JSON design; `.solidcraft` from earlier releases still opens) | yes | yes |
| `.scprt` (part), `.scasm` (assembly) — same design file under another name | yes | yes |
| `.scdwg` drawing file (beside the design) | yes | yes |
| `.json` self-contained design | yes | yes |
| **STEP** (AP203, AP214, AP242) | solids, assemblies, units, names, colours, layers (as body folders) | AP242 with names, colours, component tree, body folders as layers |
| **IGES 5.3** | manifold solids, or trimmed surfaces sewn into solids | solids with names and colours |
| **DXF, SVG** | into a sketch | sketches and flat patterns as DXF; view/face DXF exports; drawings as SVG |
| **3MF, STL, OBJ** | mesh bodies | yes (3MF with per-face B-rep tags; `objects: component` grouping) |
| **glTF 2.0** (`.glb`, `.gltf`+`.bin`) | mesh bodies, node tree as components, materials as appearances | `.glb` with colours/metallic/roughness, metres, Y-up |
| **OpenUSD** (`.usd/.usda/.usdc/.usdz`) via cadmpeg | mesh bodies (or `geometry: "exact"` B-reps) | meshes + exact B-rep, materials, component tree; optional physics, textures |
| **FreeCAD `.FCStd`** (via cadmpeg) | sketches/features rebuilt as SolidCraft features, else solids | not yet ("cadmpeg only writes back a FreeCAD file it read") |
| **Rhino `.3dm`** (via cadmpeg) | solids | Rhino 8: exact for planar/straight bodies, else mesh (desktop only; not in browser) |
| **URDF** | — | assembly as a robot (links with meshes, mass/inertia, joints); meshes beside it |
| **MJCF** (MuJoCo), **SDF** | — | yes (`export` formats `mjcf`, `sdf`) |
| Airfoil `.dat` (Selig/Lednicer) | into a sketch | — |
| PNG, JPEG | canvases / decals | — |
| PDF / SVG / PNG (drawings), DXF flat pattern | — | yes (drawings: PDF at true paper size, SVG, PNG) |
| KiCad `.kicad_pcb` / `.kicad_pro`, Gerber | open/insert (copper, silkscreen, 3D component models) | — |
| 3MF (slicer projects, Production ext.) | yes | Send to Slicer writes 3MF |

Notes: STEP/IGES/FreeCAD/Rhino can alternatively be read via **cadmpeg** (`Preferences › General › Import with cadmpeg`, or `writer: "cadmpeg"` for STEP/IGES export). Imported meshes can be measured/moved/exported; closed meshes can be converted to solids. STEP export preserves body folders as layers, names, colours, and physical materials (CAx-IF recommended practice). URDF and OpenUSD have dedicated docs (`docs/urdf.md`, `docs/mjcf.md`, `docs/sdf.md`).

### 5.2 Scripting / headless / CLI / APIs (apart from MCP)

- **CLI `solidcraft-cli`** (same binary via `--cli`; standalone CLI-only packages too):
  - `run script.json [--out part.step] [--in design.sc] [--save …] [--param …] [--script-relative] [--fail-on-import-warnings]` — a script is `{"commands":[{"command":…, "params":…}, …]}`; example `examples/bracket.json` in the repo.
  - `eval` (alias `inspect`) — volume, area, faces… of a design or imported STEP/mesh; `exec <command> <json>` — run one command; `commands` — the whole registry as JSON; `snapshot` (`--view`, `--camera JSON`, `--transparent`, `--labels bodies`, `--tool`, `--section`, `--no-grid`, `--no-axes`, `--body name:opacity=…`); `render` (product images from a render JSON); `export`; `gpu` (list adapters/tier); `skill` (print bundled skills); `bench-assistant` (model benchmark); `mcp` (server). The CLI runs "no window and no graphics".
  - Examples from docs: `solidcraft-cli run examples/bracket.json --out bracket.step`, `solidcraft-cli exec solid.box '{"length": 20, "width": 10, "height": 5}'`, `solidcraft-cli snapshot part.sc --out preview.png --tool Pin --section z=12`, `solidcraft-cli render examples/render-studio.json --out product.png`, `solidcraft-cli eval part.step`.
  - `--param-check off|warn|strict`; `SOLIDCRAFT_*` env vars (`SOLIDCRAFT_GPU`, `SOLIDCRAFT_WAYLAND`, `SOLIDCRAFT_CLI`, `SOLIDCRAFT_CONTROL_PORT`, `SOLIDCRAFT_CONTROL_TOKEN`, `SOLIDCRAFT_UPDATE_CHECK`, `SOLIDCRAFT_NO_TELEMETRY`, `SOLIDCRAFT_CPU_TESS`, …).
- **Python**: `pip install solidcraft` / `uvx solidcraft` — a PyPI client whose wheel carries `solidcraft-cli`; talks MCP to `solidcraft-cli mcp --structured` and reads `structuredContent`; `docs/python-api.md` reports benchmarks (31 tasks + 4 real parts; 36–66 % lower cost than plain MCP, all passed). The Python client is newer than the MCP server ("Status: the client, its generated bindings and the benchmark are built and measured"; wheels are built per release and uploaded to PyPI).
- **Control protocol** (TCP JSON-lines, per-launch token) — documented in `docs/control-protocol.md` (211 KB): `engine.execute`, `engine.batch`, `engine.script`, `ui.inspect`, `ui.agent_chat`, `document.*`, `view.*`, etc. This is the automation API behind bridged MCP and scripts; at most 16 connections.
- **Browser command API**: `window.solidcraft.execute(...)` and `window.solidcraft.request(...)` in a browser tab (`docs/browser-api.md`).
- **MCP code mode**: `run_script` TypeScript, sandboxed, deterministic; `engine.script_types` gives `.d.ts`.
- **Plugins**: WebAssembly components (experimental; "may change between minor versions") adding commands, importers, themes, shaders.
- **MCP** itself (above). No other network API/service exists; SolidCraft "doesn't sell or proxy a model".

---

## 6. Documented model requirements and benchmark evidence for the assistant

**Hard requirement (docs, `agent-chat.md` §Local models):**
> "Choose a model that supports native tool calling to read or change the design. With Ollama, look for `tools` in the model's capabilities; a model that only supports chat cannot operate SolidCraft. Other OpenAI-compatible endpoints also need a model with native tool support."

For Ollama, SolidCraft checks reported capabilities in the background and warns if `tools` is missing. Models without tool support get HTTP 400 from the endpoint (e.g. `gemma3:4b`). SolidCraft does not name a preferred vendor/model in its docs and states it "doesn't sell or proxy a model and needs no key for it"; choices are yours via:
- **ACP coding agents** (installed locally, run under the user's own account): Claude Code (`@agentclientprotocol/claude-agent-acp`), Codex (`@agentclientprotocol/codex-acp`), Google Antigravity (`agy_acp_server`), OpenCode (`opencode acp`), Mistral Vibe (`vibe-acp`), XAI Grok (`grok agent stdio`), GitHub Copilot CLI, Qwen Code, goose — auto-detected. Provider-side model access/sign-in/limits are the agent's own.
- **OpenAI-compatible endpoints**: presets for Ollama (`http://localhost:11434/v1`), LM Studio (`:1234/v1`), Rapid-MLX, OpenClaw, OpenAI, Mistral, Google Gemini, Mammouth AI, OpenCode Go, DeepSeek, Qwen, Cheaper Inference, AI/ML API, LLMTR, Morse, Atlas Cloud, Atlara, bf16.ai, OpenRouter, or custom URL. Optional "Use OpenAI Responses API" for OpenAI reasoning models. Optional **Reasoning effort**, **Request timeout** (default 300 s, 30 s–1 h; raise for slow local models).
- **Anthropic-compatible endpoints** (`{base}/v1/messages`): Anthropic, DeepSeek (`https://api.deepseek.com/anthropic`), Qwen, custom.
- API keys go into the OS keychain (Credential Manager on Windows, Keychain, Secret Service); "By default it is only sent over HTTPS or to this computer"; "Allow insecure HTTP" is opt-in per endpoint with confirmation. Keychain integration of the in-app Assistant is documented only for the desktop app, so under WSL2 the keychain backend (Secret Service via D-Bus) would need to exist for stored keys; `SOLIDCRAFT_*` env or agent CLIs avoid that.

**Project benchmark — issue #4851 "Assistant: which local models work (standard test v1 and results)"** (opened 2026-10-22, still open; 11-task v1 and harder 12-task v2; Ollama, context 64K, 40K for qwen3:14b; v1 run on SolidCraft 0.19.0):

Local model conclusions as stated in the issue:

| Model | Quant / size | v1 | v2 |
|---|---|---|---|
| Muse Glimmer 30B | Unsloth UD-Q3_K_XL, 12.4 GiB | **11/11** | **7/12** (6, 7) |
| Qwen3.8 27B | Unsloth UD-Q4_K_XL | **11/11** (community run, larger GPU) | — |
| gemma4:26b (MoE, 25.2B) | Q4_K_M, 17.4 GiB | **11/11** (both runs) | **6/12** (5, 6) |
| gemma4 (latest, 7.5B) | Q4_K_M, 6.1 GiB | **11/11** | **5/12** (5, 2) |
| gemma4:12b | Q4_K_M | 10/11 | 2/12 |
| gpt-oss:20b | MXFP4, 12.8 GiB | 10/11 | 3/12 |
| qwen3-coder:30b | Q4_K_M, 17.3 GiB | 9/11 | 3/12 |
| qwen3:14b | Q4_K_M, 8.6 GiB | 8/11 | 2/12 |
| qwen3:8b | Q4_K_M | 7/11 | — |
| ornith:9b / bonsai-2:4b / qwen3.5:4b / granite4:3b | various | 6, 6, 5, 5 /11 | — |
| qwen2.5:7b | Q4_K_M, 4.4 GiB | 4/11 | — |
| llama3.1:8b | Q4_K_M, 4.6 GiB | 3/11 | — |
| llama3.2:3b | — | 2/11 | — |
| qwen2.5-coder:7b, granite3.3:8b | — | 0/11 (write calls as text) | — |
| gemma3:4b | — | 0/11 (no tool support, HTTP 400) | — |
| deepseek-r1:14b | — | 0/11 (never calls a tool) | — |

Stated recommendations (verbatim bullets):
- "**Recommended for ~16 GB VRAM:** Muse Glimmer 30B (UD-Q3_K_XL)."
- "**Recommended for more than 16 GB:** Qwen3.8 27B (UD-Q4_K_XL)."
- "**Recommended for ~8 GB VRAM:** gemma4 (`gemma4:latest`, 7.5B, 6.1 GiB): 11/11. Runner-up: qwen3:8b (7/11)."

With the RX 9070 XT being a **16 GB** card, the ~16 GB tier (Muse Glimmer 30B, UD-Q3_K_XL) is the project's own match. v2 caveat from the issue: "v2 separates the models that v1 could not… Muse scored 6/12 and 7/12, while gemma4 scored 5/12 and 2/12… no model passed the revolved pin, shelled enclosure, revolute joint, or fully constrained sketch in any run" and "One run is not enough to rank close scores." The issue says its test has been extended ("standard model test v2 (hard)") and a headless runner/checker lives in `dutchman-cad/pilot/bench` (third-party repo).

**Hosted-model results in the same issue's comments** (user `dj1encore`, 2026-12-11; OpenRouter; headless Linux `solidcraft-cli`; `reasoning.effort: high`; default 4,096 `max_tokens` cap):
- v1, 11 tasks, SolidCraft 0.58.0 — 11/11: `deepseek/deepseek-v4.1-flash-20261017` (136 s), `qwen/qwen4-max-20261115` (166 s), `z-ai/glm-5.3-flash-20260826` (110 s), `qwen/qwen4-35b-a3b-20261203` (155 s).
- v2, 12 tasks, 0.58.0 — 12/12: `deepseek/deepseek-v4.1-flash-20261017` (515 s, 101 reqs, $0.075; "Clean sweep"), `qwen/qwen4-max-20261115` (523 s, 75 reqs, $0.425); 11/12: `z-ai/glm-5.3-flash-20260826` (failed `02-revolved-groove` at the 4,096 cap); 10/12: `qwen/qwen4-35b-a3b-20261203`.
- v2, 12 tasks, 0.60.1 (initial → with retries): `deepseek/deepseek-v4.1-flash-20261017` 12/12 (588 s, $0.563), `qwen/qwen4-35b-a3b-20261203` 10→12, `tencent/hy4-flash-20261116` 10→12, `qwen/qwen4-max-20261115` 11/12, `z-ai/glm-5.3-flash-20260826` 9→11, `qwen/qwen3.8-flash-20260826` 9→11, `minimax/minimax-m3.1-flash-20261019` 7/12. The comment warns that average prompt size per request jumped between 0.58.0 and 0.60.1 (deepseek-v4.1-flash ≈18.6k → ≈109k prompt tokens/request) and that most failures were completions truncated at 4,096 tokens while reasoning.
- These are community-run, small-N, version-dependent numbers, labelled by the issue itself as its results; treat them as directional, not as an endorsement.

**Measuring it yourself:** `solidcraft-cli bench-assistant --connect 127.0.0.1:9271 --base-url http://localhost:11434/v1 --model qwen2.5:7b --json results.json --markdown results.md` runs the v1 tasks against a running app with a control port (`--tasks`, `--repeat`, `--timeout-s`; failure categories include "wrote the call as text", "the endpoint refused tools", "hit the request limit", "wrong result"). It replaces the open design and sets the benchmark agent's permissions to All — save work first.

**Other model-facing facts:** the default MCP tool list costs ≈6,800 tokens of tools+instructions vs ≈18,900 for `--all-tools` (measured with Claude Sonnet 5.5 in Claude Code); `--compact` / Preferences › AI › Compact output shrinks `inspect_design` and JSON replies for "agents that pay for every byte"; `run_script` (TypeScript) and `batch` exist to cut round trips; `skill_reference` provides the six bundled Agent Skills.

---

## 7. Does the browser app run locally or need a server/account?

**Runs fully locally in the browser; no account; no server-side compute.**

- `docs.solidcraft.io/`: "a **web app** in the browser (wasm, WebGPU or WebGL2), try it here".
- Getting started: "The same app runs in the browser: open SolidCraft on the web (`?sample` opens the sample part, `?webgl` forces WebGL2 where WebGPU is missing or misbehaves…). Designs are saved in the browser's private file storage, which needs HTTPS or localhost."
- "After the first visit the web app works offline: the browser keeps a copy of it. Online, each launch gets the latest published build … offline, when the network doesn't answer within a few seconds … the kept copy starts." Installable as a PWA (Chrome/Edge install prompt; Safari Add to Dock / Add to Home Screen).
- Privacy page: "The browser app runs in your browser. Designs stay in the browser's private storage or in files you choose to open and save; SolidCraft does not upload them. The app keeps a copy of itself in your browser so it works offline, and checks for a newer build from the site that serves it. Clearing the site's data can remove designs kept in browser storage…"
- **No account** anywhere: "SolidCraft has no accounts." The website has no forms/login.
- Self-hosting: Docker image `ghcr.io/tangency-labs/solidcraft-web` "serves the app with nginx on port 8080 and keeps nothing on the server: designs stay in each visitor's browser." `docker run -d --name solidcraft -p 8080:8080 --restart unless-stopped ghcr.io/tangency-labs/solidcraft-web:latest`, or `packaging/docker/compose.yaml`. "On another machine the browser only saves designs over HTTPS, so put a reverse proxy with a certificate in front (Caddy, Traefik, nginx); the app works under any URL path." Or serve the static `solidcraft-web-0.68.0.zip`.
- URLs: `https://app.solidcraft.io/` ("Stable entry point"), `https://solidcraft.io/app`, `https://docs.solidcraft.io/app/` (always latest release), plus `/app-rc/` and `/app-edge/`.
- Embed/link API: `?open=<encoded HTTPS URL>` (or same-origin path when self-hosted), `?embed`, `?embed=editor` (page moves designs in/out via `document.export` / `document.import`), `window.solidcraft.execute/request`.
- Browser constraints: WebGPU preferred, WebGL2 via `?webgl`; persistent storage needs HTTPS or localhost; the release asset `solidcraft-web-0.68.0.zip` is 106 MB.

---

## 8. Nix specifics (directly relevant to the flake plan)

Upstream ships `flake.nix` + `flake.lock` at the repo root (`description = "SolidCraft — native app development shell and package for Linux and macOS"`; input `nixpkgs` = `nixos-unstable`; `systems = [ x86_64-linux aarch64-linux aarch64-darwin ]`).

- **Outputs**: `devShells.default` (mkShellNoCC with `LD_LIBRARY_PATH` and driver dirs; "brings no toolchain of its own… the ones already on PATH keep their build cache and their linker"), `devShells.rust` (cargo/rustc/rustfmt/clippy, `CARGO_TARGET_DIR=target/nix`), `packages.default = packages.solidcraft` (`rustPlatform.buildRustPackage`, builds and installs `-p solidcraft -p solidcraft-cli`, `doCheck = false` because "`cargo xtask ci` is the test gate (it wants a wasm target and a GPU); the sandbox has neither", `buildInputs = runtimeLibs ++ [ zstd ]`, installs the `.desktop` files, MIME XML and hicolor icons on Linux, wraps `solidcraft` with `LD_LIBRARY_PATH`, `zenity` suffix on PATH, `XDG_DATA_DIRS` incl. `$out/share` and `/run/opengl-driver/share`), `apps.default` and `apps.solidcraft` (desktop), `apps.cli` (`$out/bin/solidcraft-cli`).
- `docs/nix.md` usage: `nix-command` + `flakes` experimental features; `nix run github:bherbruck/solidcraft#solidcraft -- --sample` (old org URL; equivalent `tangency-labs`), `nix run .#cli -- --version`, `nix build …#solidcraft`, `nix profile install …#solidcraft` (installs desktop entry, MIME definition, icons on Linux; on macOS only binaries — use the `.dmg` for an app bundle), or `packages.${system}.solidcraft` in `environment.systemPackages` / `home.packages`.
- **Linux runtime deps in the wrapper**: `wayland libxkbcommon libglvnd vulkan-loader dbus` and `libx11 libxcursor libxi libxrandr libxrender libxext libxcb`; plus `/run/opengl-driver/lib` and `/run/opengl-driver/share` (NixOS: `hardware.graphics.enable = true`; keep drivers consistent with the compositor). Non-NixOS: may need `nixGL` (e.g. `nix run github:nix-community/nixGL#nixGLIntel -- ./result/bin/solidcraft --sample`). "If a window is black, first verify that you launched the newly wrapped package and that your system exposes a functioning GPU driver. `WGPU_BACKEND=vulkan` selects Vulkan for diagnosis; a loader without a usable driver still cannot render. OpenGL rendering uses 1x anti-aliasing…"
- **Wayland/XWayland**: XWayland whenever `DISPLAY` exists (file drag-and-drop only works on X11), native Wayland on niri/Hyprland (from `XDG_CURRENT_DESKTOP` + Wayland socket); `SOLIDCRAFT_WAYLAND=1|0`; Preferences › Graphics › Window system.
- **Build from source**: Rust/Cargo "1.95 or newer, as declared in the workspace manifest" (`docs/building.md`); getting-started says `rust-toolchain.toml` pins 1.99.1; `cargo run --release -p solidcraft -- --sample`; `cargo build --locked --release -p solidcraft-cli`; wasm: `trunk build --release --public-url ./` (WebGPU, `?webgl` for WebGL2).
- **Implications/risks for a downstream flake**:
  - Pinning by tag/commit of `tangency-labs/solidcraft` pulls a large workspace and compiles for a long time (no binary cache in nixpkgs unless/until packaged there; `doCheck=false`; `cargo xwin` not needed on Linux). Consider `inputs.solidcraft.url = "github:tangency-labs/solidcraft/v0.68.0"` and reusing its `packages.${system}.solidcraft`, or the release tarballs as a fixed-output derivation.
  - The upstream package adds desktop files/icons and wraps `solidcraft`; `solidcraft-cli` is installed unwrapped (it is the same binary with `--cli` and loads no graphics libs; the wrapper on `solidcraft` is what sets `LD_LIBRARY_PATH` — if `solidcraft-cli mcp` ever needs to dlopen anything, it inherits nothing from the `solidcraft` wrapper, so call `solidcraft --cli …` if in doubt).
  - **NixOS-WSL**: the flake comment says Mesa/ICD descriptions come from the *system* at `/run/opengl-driver` "since that is the driver stack the compositor runs on". Inside WSL2 there is no Linux compositor; WSLg's d3d12-backed Mesa may not appear in `/run/opengl-driver`, so the GUI's GPU path needs testing; the software fallback exists. The headless CLI (`packages.solidcraft` gives `$out/bin/solidcraft-cli`, or `apps.cli`) is the low-risk dependency for MCP.
  - The repo's docs still link `github.com/bherbruck/solidcraft` in many places (and `flake.nix meta.homepage`); the canonical org is `tangency-labs`. Old-name artefacts (`solvecraft*`, `.solvecraft`, `ai.storyteller.solidcraft`) are gone or auto-migrated — don't pin to old names.
  - No NixOS module, systemd unit, or home-manager module upstream. If the workflow needs a persistent headless MCP server, that unit would be yours: e.g. `ExecStart=${pkgs.solidcraft}/bin/solidcraft-cli mcp --headless --http 127.0.0.1:8765 --http-token-file /run/secrets/… --http-info-file …` (loopback + bearer token by design), with `--in` pointing at a design file and `--allow-path` scoped to the tool-storage folder.
  - Telemetry/update check: for a locked-down flake deployment set `DO_NOT_TRACK=1` (or `SOLIDCRAFT_NO_TELEMETRY=1`) and `SOLIDCRAFT_UPDATE_CHECK=0` in the environment, or build with `--no-default-features` minus `usage-stats` per `docs/privacy.md`.

---

## 9. Things not documented / to verify before committing the plan

1. **WSLg support is untested/undocumented** (see §2.5). Plan for headless CLI in WSL2, or the desktop app on Windows with an agent in WSL (documented).
2. **AMD GPU compute for local LLMs under WSL2** is outside SolidCraft's scope: SolidCraft only talks HTTP to an OpenAI/Anthropic-compatible endpoint (Ollama/LM Studio etc.). Whether Ollama/LM Studio see the RX 9070 XT in WSL2 is a separate stack decision.
3. **Keychain for API keys** in the in-app Assistant relies on the OS keychain (Secret Service on Linux); in a WSL2/NixOS distro without a Secret Service provider, storing keys there may not work — agent CLIs (env vars / own login files) or `SOLIDCRAFT_*` env vars avoid this.
4. **Nix store paths vs WSL**: bridged mode expects the app's runtime-control token file under `$XDG_DATA_HOME/solidcraft/control/` or `%LOCALAPPDATA%\SolidCraft\control\`; `SOLIDCRAFT_CONTROL_DIR` / `SOLIDCRAFT_CONTROL_TOKEN` / `SOLIDCRAFT_CLI` override paths — useful for systemd units.
5. **Benchmarks are small-N and version-sensitive** (issue #4851 results are from Oct 2026 on 0.19.0; the OpenRouter comment from Dec 2026 on 0.58.0/0.60.1). Re-run `solidcraft-cli bench-assistant` against your pinned version and chosen backend before locking a model.
6. **The GitHub repo page numbers** (22,220 stars, 3,234 forks, 152 releases, created 2026-10-07) are as displayed at research time; treat as context, not a stability signal.
7. Click-to-expand download-page panels ("Verification & package details") were text-extractable; still, use `SHA256SUMS.txt` as the source of truth (done here).

---

## 10. Source list

Website: https://solidcraft.io/ · https://solidcraft.io/download/ · https://solidcraft.io/mcp/ · https://solidcraft.io/features/ · https://solidcraft.io/docs/ · https://solidcraft.io/licenses/ · https://solidcraft.io/privacy/ · https://solidcraft.io/developers/ · https://solidcraft.io/llms.txt · https://solidcraft.io/notices/SolidCraft-MIT.txt · https://solidcraft.io/notices/SolidCraft-Apache-2.0.txt

Docs: https://docs.solidcraft.io/ · /guide/getting-started.html · /guide/mcp.html · /guide/files.html · /guide/agent-chat.html · /guide/updates.html · /print.html · (book sources in repo: docs/book/src/guide/troubleshooting.md, nix.md, managed-deployment.md)

GitHub (repo tangency-labs/solidcraft, branch main / tag v0.68.0): README.md · LICENSE-MIT · LICENSE-APACHE · LICENSE-BRAND · DISCLAIMER.md · flake.nix · docs/mcp.md · docs/agent-chat.md · docs/nix.md · docs/downloads.md · docs/compatibility.md · docs/control-protocol.md · docs/features.md · docs/privacy.md · docs/building.md · docs/scripts.md · docs/python-api.md · docs/render-backends.md · docs/architecture.md · docs/features.md · https://github.com/tangency-labs/solidcraft/releases/tag/v0.68.0 · https://github.com/tangency-labs/solidcraft/releases/download/v0.68.0/SHA256SUMS.txt · https://github.com/tangency-labs/solidcraft/issues/4851 (+ its comments via GitHub API) · https://github.com/tangency-labs/solidcraft/pull/4930

Other: https://github.com/tangency-labs/solidcore · https://tangency-labs.github.io/solidcore/ · https://ghcr.io/tangency-labs/solidcraft-web (image name from docs) · https://www.amd.com/en/products/graphics/desktops/radeon/9000-series/amd-radeon-rx-9070xt.html (16 GB GDDR6, 256-bit, Linux x86-64 support)

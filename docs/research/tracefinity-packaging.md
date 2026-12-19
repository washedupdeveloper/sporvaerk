# Tracefinity packaging research (for a Nix flake, x86_64-linux, CPU-only ONNX)

Researched 2026-12-19 from the live repo `tracefinity/tracefinity` (MIT). Evidence is from a `git clone --depth 1` of `main` at commit `11dcd13e2dd0be1a1e7e72490afec2f057435a1c` (2026-12-18), raw files on `main`, the GitHub API, PyPI JSON/wheels, and npm registry. Latest release tag: **0.12.0** (published 2026-12-18, no release assets); `main` is 7 commits ahead of 0.12.0. Repo has **no Nix files**. Default branch `main`, not archived.

Notes: dependency versions below are the latest that satisfy the repo's loose `requirements.txt` pins as of 2026-12-19. Docker image is `linux/amd64` + `linux/arm64`, ~2.7 GB amd64.

---

## 1. Exact build steps for the single-container image

`Dockerfile` (repo root) is a two-stage build:

**Stage 1 - frontend (`FROM node:24-slim AS frontend-build`)**
- `RUN corepack enable pnpm`
- `WORKDIR /frontend`
- `COPY frontend/package.json frontend/pnpm-lock.yaml frontend/pnpm-workspace.yaml ./`
- `RUN pnpm install --frozen-lockfile`  (pnpm version is pinned by `frontend/package.json` → `"packageManager": "pnpm@10.29.2"`, lockfileVersion 9.0; `.npmrc` sets `strict-peer-dependencies=true`, `auto-install-peers=true`, `minimum-release-age=1440`, `block-exotic-subdeps=true`, `strict-dep-builds=true`; `pnpm-workspace.yaml` sets `minimumReleaseAge: 4320` with `next`/`@next/*` excluded)
- `COPY frontend/ ./`
- `ENV NEXT_PUBLIC_API_URL=` (empty → frontend uses **relative URLs**, same origin)
- `ENV NEXT_TELEMETRY_DISABLED=1`
- `RUN pnpm run build` → `next build` (Next.js **16.4.5**, React 19.0.0, TypeScript 5.7.3; `frontend/next.config.js` sets `output: 'standalone'` and `rewrites()` for `/api/:path*` and `/storage/:path*` to `process.env.BACKEND_URL || 'http://localhost:8000'`; `BACKEND_URL` is read at **build time** and baked into `server.js` — per `docs/gotchas.md`, runtime env cannot change it).

Prerequisite versions from README: Python 3.11+ (Docker uses **3.12**), Node.js **24+**, pnpm. CI tests use Node 24 and Python 3.12. `docs/gotchas.md` warns Node 26 images ship without corepack, so stay on Node 24.

**Stage 2 - runtime (`FROM python:3.12-slim`)**
- `apt-get update && apt-get upgrade -y && apt-get install -y --no-install-recommends libgl1 libsm6 libxext6 libxrender1 nginx supervisor gosu` plus `libglib2.0-0t64` (fallback `libglib2.0-0`) (the `libgl1`/X libs are needed because `transparent-background` pulls non-headless OpenCV; see §2)
- `COPY --from=frontend-build /usr/local/bin/node /usr/local/bin/node` (uses the Node 24 binary from stage 1, not Debian's EOL nodejs)
- `WORKDIR /app`
- `COPY backend/requirements.txt ./backend/`
- `RUN pip install --no-cache-dir --upgrade pip`
- `RUN pip install --no-cache-dir --no-deps torch torchvision --index-url https://download.pytorch.org/whl/cpu` (CPU-only torch; its deps like pillow/filelock resolve from PyPI in the next step)
- `RUN pip install --no-cache-dir -r backend/requirements.txt`
- `COPY backend/ ./backend/`
- `COPY --from=frontend-build /frontend/.next/standalone ./` → `/app/server.js` + `/app/.next/...` + minimal `node_modules`
- `COPY --from=frontend-build /frontend/.next/static ./.next/static`
- `COPY --from=frontend-build /frontend/public ./public`
- `RUN mkdir -p /app/storage/uploads /app/storage/processed /app/storage/outputs`
- non-root user `tracefinity` UID/GID 1000 (`useradd -r -u 1000 -g tracefinity -d /app -s /sbin/nologin`); `mkdir -p /app/.u2net`; `chmod -R 777 /app/storage /app/.u2net /app/.next` and `/var/lib/nginx /var/log/nginx`, `/tmp/nginx /tmp/supervisor`
- nginx site written to `/etc/nginx/sites-enabled/tracefinity.conf` (heredoc in Dockerfile); nginx pid moved to `/tmp/nginx/nginx.pid`, `error_log stderr`, `user tracefinity`
- supervisor config at `/etc/supervisor/conf.d/tracefinity.conf` (heredoc)
- `COPY docker-entrypoint.sh /usr/local/bin/`; `ENTRYPOINT ["docker-entrypoint.sh"]`, `CMD ["supervisord", "-c", "/etc/supervisor/conf.d/tracefinity.conf"]`
- `EXPOSE 3000`; `ARG APP_VERSION=dev` → `ENV APP_VERSION`
- Final `ENV`s: `GEMINI_IMAGE_MODEL="gemini-3-pro-image-preview"`, `STORAGE_PATH=/app/storage`, `U2NET_HOME=/app/.u2net`, `NUMBA_CACHE_DIR=/tmp/numba_cache`, `HOME=/app`

**How frontend is built and served**
- Next.js 16 standalone build; **not** served as static files by FastAPI. Backend (FastAPI) only serves `/api/*` and mounts `/storage` (StaticFiles), plus `GET /health`. **No static frontend in backend.**
- Runtime processes (supervisor), three separate ports:
  - **nginx** public listener **:3000**; `client_max_body_size 25m`; `location /api/ { proxy_pass http://127.0.0.1:8000; proxy_read_timeout 120s; proxy_connect_timeout 10s; proxy_send_timeout 30s; ... }`; `location /storage/ { proxy_pass http://127.0.0.1:8000; }`; `location / { proxy_pass http://127.0.0.1:3001; proxy_http_version 1.1; Upgrade/Connection upgrade; }`
  - **backend**: `uvicorn app.main:app --host 127.0.0.1 --port 8000`, `directory=/app/backend`, `environment=STORAGE_PATH="/app/storage"`
  - **frontend**: `node server.js`, `directory=/app`, `environment=PORT="3001",HOSTNAME="127.0.0.1"`
- `server.js` listens on `HOSTNAME`/`PORT`; `HOSTNAME` must be set explicitly (`docs/gotchas.md`: Docker sets it to container id, nginx then got connection refused on 127.0.0.1:3001).
- Next rewrites are also present in `server.js` (default destination `http://localhost:8000`), so the Next process can proxy `/api` and `/storage` itself if hit directly, but the shipped topology puts nginx in front.
- `docker-entrypoint.sh`: creates `/app/storage`, `/app/storage/{uploads,processed,outputs}`, `/tmp/nginx`, `/tmp/supervisor`, `/app/.u2net`, `/app/.transparent-background`; checks `STORAGE_PATH` writability; when running as root remaps `tracefinity` user to `PUID`/`PGID` (default 1000:1000), chowns storage if owner differs, injects `user=root` / `user=tracefinity` into the supervisor config; when non-root (`--user`) it skips remap and `exec "$@"`.
- `backend/Dockerfile` also exists (dev-only: python:3.12-slim, uvicorn on 0.0.0.0:8000, no frontend) — not used for the single-container image.

**How the backend starts**
- `uvicorn app.main:app --host 127.0.0.1 --port 8000` with cwd `/app/backend`. **One worker only** — `docs/architecture.md`: "the shipped backend runs one Uvicorn worker, as required by its in-memory JSON stores"; locks are process-local.
- FastAPI app: `backend/app/main.py`; no `/docs`, `/redoc`, no OpenAPI (`openapi_url=None`); CORS middleware with `settings.cors_origins` (default `["http://localhost:3000","http://localhost:4001"]`; env `CORS_ORIGINS` parsed as JSON list); mounts `/storage` StaticFiles at `settings.storage_path`; routers under `/api`.

---

## 2. Python dependencies of note, and x86_64-linux wheel availability

`backend/requirements.txt` (unpinned lower bounds, resolved latest as of 2026-12-19). `backend/requirements-gpu.txt` = `onnxruntime-gpu[cuda,cudnn]>=1.23.0` (optional; not needed CPU-only).

| Requirement | Latest satisfying | cp312 manylinux x86_64 wheel? | Notes |
|-|-|-|-|
| `fastapi>=0.109.0` | 0.168.3 | pure Python (`py3-none-any`) | |
| `uvicorn[standard]>=0.27.0` | 0.58.0 | pure Python + uvloop 0.24.0 / httptools 0.9.0 / watchfiles 1.3.0 (abi3) / websockets 17.4 wheels exist | |
| `python-multipart>=0.0.9` | 0.0.37 | pure Python | |
| `opencv-python-headless>=4.9.0` | 5.1.0.95 | `cp37-abi3-manylinux2014/2_17/2_28_x86_64` | See conflict below: `transparent-background` drags non-headless `opencv-python` too |
| `numpy>=2.0.0` | 2.5.5 | `cp312-manylinux_2_27/2_28_x86_64` | rembg 2.0.94 requires `numpy>=2.5.5` |
| `google-genai>=1.0.0` | 3.12.0 | pure Python | imported lazily only for gemini/OpenRouter paths |
| `httpx>=0.27.0` | 0.29.0 | pure Python | |
| `shapely>=2.0.7` | 2.2.0 | `cp312-manylinux_2_24/2_28_x86_64` | |
| `manifold3d>=3.0.0,<4` | **3.5.5** (4.0.0 is latest but excluded; 4.0 removed FillRule / renamed kwargs) | `cp312-manylinux_2_27/2_28_x86_64` | **must pin <4**; STL/3MF generation |
| `trimesh>=4.0.0` | 5.2.5 | pure Python | `import trimesh` lazily inside STL export |
| `lxml>=4.0.0` | 6.2.1 | `cp312-manylinux2014/2_26+2_28_x86_64` | listed, not directly imported in `backend/app` |
| `pydantic>=2.6.0` | 2.14.4 | pure Python (+pydantic-core cp312 manylinux wheel) | |
| `pydantic-settings>=2.1.0` | 2.16.4 | pure Python | |
| `bcrypt>=4.0.0` | 5.1.0 | abi3 manylinux x86_64 | verify-only for imported hashes |
| `cryptography>=42.0.0` | 51.0.1 | cp311-abi3 manylinux x86_64 | AES-256-GCM for 2FA secrets |
| `aiofiles>=23.2.0` | 25.1.0 | pure Python | |
| `Pillow>=13.0.0` | 13.0.0 | `cp312-manylinux_2_27/2_28_x86_64` | |
| `pillow-heif>=0.16.0` | 1.9.0 | `cp312-manylinux_2_27/2_28_x86_64` | optional import; registers HEIC opener |
| `transparent-background>=1.3.0` | 1.3.4 | pure Python wheel, **but pulls heavy deps**: `torch>=1.7.1`, `torchvision>=0.8.2`, `opencv-python>=4.6.0.66` (NOT headless), `timm>=1.0.3`, `kornia>=0.5.4`, `albumentations>=1.3.1`, `albucore`, `gdown`, `wget`, `easydict`, `pyyaml`, `tqdm`, `pymatting>=1.1.13` | InSPyReNet (`inspyrenet` tracer); lazily imported only when that tracer is used |
| `rembg>=2.0.75` | **2.0.94** (`requires_python <4.0,>=3.12`) | pure Python wheel | deps: `numpy>=2.5.5`, `pillow<14,>=13`, `scipy<2,>=1.18.1`, `tqdm`, `fastjsonschema`, `certifi`, `pymatting<2,>=1.1.16`; `onnxruntime` only via extras (`rembg[cpu]` pins `onnxruntime>=1.23.2,<2`), already listed separately here |
| `onnxruntime>=1.17.0` | **1.32.0** (CPU) | `onnxruntime-1.32.0-cp312-cp312-manylinux_2_28_x86_64.whl` | CPU-only is what we want; `TRACEFINITY_ONNX_PROVIDER=cpu` forces CPUExecutionProvider |
| `torch>=2.0.0` | 2.16.0 | `cp312-manylinux_2_28_x86_64` on PyPI, **but PyPI Linux wheel pulls CUDA toolkit + nvidia-\* packages** (`cuda-toolkit==13.2.2`, `nvidia-cublas`, `nvidia-cudnn-cu13`, `triton`, ...) | Docker installs CPU-only torch from `https://download.pytorch.org/whl/cpu` with `--no-deps` first. In Nix: use nixpkgs `torch`/`torchvision` (CPU) or the PyTorch CPU wheel index; do NOT let pip resolve torch from PyPI |
| `torchvision>=0.15.0` | 0.29.2 | `torchvision-0.29.2-py3-none-manylinux_2_28_x86_64.whl` (needs `torch>=2.14.0`) | |

Transitive deps worth knowing (from PyPI metadata, wheels exist for cp312 x86_64):
- `scipy` 1.18.1, `numba` 0.68.1 + `llvmlite` 0.50.0 (pulled by `pymatting`, which **rembg imports at import time** in `rembg/bg.py` → numba is loaded on backend startup; Docker sets `NUMBA_CACHE_DIR=/tmp/numba_cache`)
- `albumentations` 2.0.8 → `albucore` 0.3.17 (→ `numkong`, `stringzilla`), pulls `opencv-python-headless>=4.9.0.80`; `albucore` modern versions need compiled deps
- `timm` 1.0.32 → `huggingface_hub`, `safetensors` (import-time only; no download at runtime for the `inspyrenet` path)
- `kornia` 0.9.2 → `kornia-rs` (compiled wheel)
- `gdown` 7.0.0 → `beautifulsoup4`, `requests[socks]`, `urllib3`, `filelock`, `tqdm`; `wget` 3.2 pure Python; `easydict` 1.15
- uvicorn standard extras: uvloop, httptools, watchfiles, websockets, python-dotenv, PyYAML

**Wheel conclusions for x86_64-linux (glibc NixOS):** every direct/transitive requirement has either a `py3-none-any` wheel or a `cp312 manylinux_2_17..2_28 x86_64` wheel. manylinux_2_28 needs glibc ≥ 2.28 (NixOS is newer) but prebuilt wheels hardcode dynamic loader/library paths, so in Nix prefer nixpkgs packages (`opencv4`, `onnxruntime`, `torch`, `torchvision`, `numpy`, `scipy`, `numba`, `shapely`, `manifold3d`, `trimesh`, `pillow`, `pillow-heif`, etc.) and `autoPatchelfHook` for whatever must come from wheels. Python must be **3.12** (rembg 2.0.94 and numpy 2.5.5 require ≥3.12; Docker pins 3.12; CI uses 3.12).

Packaging pitfalls:
- `opencv-python-headless` (requirements.txt) and `opencv-python` (via transparent-background) both install a `cv2` package — install order decides which wins; Docker also installs `libgl1` for the non-headless one. Nix should depend on a single `opencv` (nixpkgs `opencv4`) and avoid both wheels.
- `manifold3d` must stay `<4`.
- `transparent-background` is only needed if the `inspyrenet` tracer is offered; the default local tracers are `isnet`, `birefnet-lite`, `inspyrenet` (`DEFAULT_LOCAL_TRACERS` in `backend/app/services/tracer_registry.py`). `TRACERS=isnet` drops the torch/transparent-background/inspyrenet requirement entirely for a CPU-only hobby install (torch is imported only in the `inspyrenet` branch; `torchvision` is only a transparent-background dep; `rembg`'s isnet/birefnet paths use onnxruntime only).

---

## 3. Local tracer model weights: URLs, filenames, cache locations, offline pre-seeding

All local weights are downloaded lazily/automatically; none are baked into the image (`docs/resource-requirements.md`: "The image holds no model weights. They download when first needed into the container under `/app`, not the storage volume, so a recreated container downloads them again.").

### 3a. rembg models (u2netp paper detection, isnet, birefnet-lite, birefnet-general)

Verified against **rembg 2.0.94** wheel (`rembg/sessions/*.py`, `rembg/sessions/base.py`, `rembg/download.py`).

| App tracer id | rembg session name (`REMBG_MODELS` in `tracer_registry.py`) | File name on disk | Download URL | Checksum (md5) | Size (HEAD Content-Length) |
|-|-|-|-|-|-|
| always (paper detection, `ImageProcessor`) | `u2netp` | `u2netp.onnx` | `https://github.com/danielgatis/rembg/releases/download/v0.0.0/u2netp.onnx` | `8e83ca70e441ab06c318d82300c84806` | 4,574,861 B (~4.6 MB) |
| `isnet` (default) | `isnet-general-use` | `isnet-general-use.onnx` | `https://github.com/danielgatis/rembg/releases/download/v0.0.0/isnet-general-use.onnx` | `fc16ebd8b0c10d971d3513d564d01e29` | 178,648,008 B (~179 MB) |
| `birefnet-lite` | `birefnet-general-lite` | `birefnet-general-lite.onnx` | `https://github.com/danielgatis/rembg/releases/download/v0.0.0/BiRefNet-general-bb_swin_v1_tiny-epoch_232.onnx` | `4fab47adc4ff364be1713e97b7e66334` | 224,005,088 B (~224 MB) |
| `birefnet-general` (GPU-required tracer, not in default list) | `birefnet-general` | `birefnet-general.onnx` | `https://github.com/danielgatis/rembg/releases/download/v0.0.0/BiRefNet-general-epoch_244.onnx` | `7a35a0141cbbc80de11d9c9a28f52697` | 972,666,916 B (~973 MB) |

**Cache location and env vars (rembg 2.0.94, `BaseSession`):**
- `rembg_home()`: if `U2NET_HOME` is set → `os.path.expanduser(U2NET_HOME)`; else `REMBG_HOME` env if set; else `$XDG_DATA_HOME/rembg` if `XDG_DATA_HOME` set; else `~/.rembg`.
- `model_dir()` = `<rembg_home>/models/<session-name>` (e.g. `$U2NET_HOME/models/isnet-general-use/isnet-general-use.onnx`).
- `legacy_home()` = `U2NET_HOME` if set else `$XDG_DATA_HOME/.u2net` else `~/.u2net`; `resolve_existing()` accepts a file either in `model_dir()` **or** flat in `legacy_home()` (e.g. `$U2NET_HOME/isnet-general-use.onnx`). So **both** `$U2NET_HOME/models/<name>/<name>.onnx` and `$U2NET_HOME/<name>.onnx` are recognized.
- On a miss, `download.retrieve()` makes the directory, downloads via `urllib` with `certifi` CAs (overridable with `REQUESTS_CA_BUNDLE` / `CURL_CA_BUNDLE` / `SSL_CERT_FILE`), verifies md5 against the table above, writes a temp `.part` file in the same directory and `os.replace`s it. An existing file whose md5 mismatches is re-downloaded. `MODEL_CHECKSUM_DISABLED` (any value) disables the md5 check.
- Docker sets `U2NET_HOME=/app/.u2net`, so in the image weights land under `/app/.u2net/models/...` (and legacy flat `/app/.u2net/<name>.onnx` is also read).
- **Startup dependency:** `backend/app/api/routes.py:229` does `image_processor = ImageProcessor()` at module import; `ImageProcessor.__init__` (`image_processor.py:119-131`) calls `rembg.new_session("u2netp", providers=...)` when `is_onnx_available()`. So `u2netp.onnx` is loaded (and downloaded if absent) **at backend startup**, regardless of tracer/API-key mode. Offline with no `u2netp.onnx` → import/startup fails. Other tracers are initialized on first use (`AITracer.__init__` → `_init_saliency_backend()` → `new_session(...)` when a trace request uses that tracer), so their weights download on first trace, not at boot.
- Pre-seeding offline: **yes**. Drop the `.onnx` files (md5 must match above) into a directory and point `U2NET_HOME` there. If the directory is a read-only Nix store path and all needed files exist with matching md5, rembg's `resolve_existing()` returns them without writing. If a model is missing, the download attempt will fail (and cannot write into the store) — pre-seed every model you allow in `TRACERS`, and consider `MODEL_CHECKSUM_DISABLED=1` only if you must use differently-built files (not recommended; sizes/md5 above are from the exact URLs).

### 3b. transparent-background / InSPyReNet (`inspyrenet` tracer)

Verified against **transparent-background 1.3.4** wheel (`transparent_background/Remover.py`, `config.yaml`).
- `cfg_path = os.environ.get('TRANSPARENT_BACKGROUND_FILE_PATH', os.path.abspath(os.path.expanduser('~')))`
- `home_dir = <cfg_path>/.transparent-background`; created with `os.makedirs(exist_ok=True)`; on every `Remover()` construction, if `<home_dir>/config.yaml` is missing it is **copied from the package** there.
- Checkpoint for `mode="base"` (the app uses `Remover(mode="base", device=...)`): `<home_dir>/ckpt_base.pth`
  - URL: `https://github.com/plemeri/transparent-background/releases/download/1.2.12/ckpt_base.pth`
  - md5: `d692e3dd5fa1b9658949d452bebf1cda`
  - size: 367,520,613 B (~350 MiB / 368 MB)
  - Download via `wget.download(url, path)` (the pure-Python `wget` package) when file missing **or** md5 differs (`config.yaml` has `md5: "d692e3dd5fa1b9658949d452bebf1cda"`; `md5: NULL` for base-nightly).
- Docker sets `HOME=/app` (no `TRANSPARENT_BACKGROUND_FILE_PATH` in the current Dockerfile, though `docs/gotchas.md` mentions it and the entrypoint creates `/app/.transparent-background`), so weights land at `/app/.transparent-background/ckpt_base.pth` with a `config.yaml` beside it.
- **This directory must be writable**: `Remover.__init__` always `os.makedirs(home_dir)` and copies `config.yaml` there, even when the checkpoint already exists. So `TRANSPARENT_BACKGROUND_FILE_PATH` must point to writable state (or `HOME` must be writable), not a read-only store path. Pre-seed by copying/symlinking `ckpt_base.pth` (md5 matching) + letting the copy of `config.yaml` be created on first use (or copy the package's `config.yaml` yourself). `boot-check.sh` explicitly exercises this path as an arbitrary UID.
- `inspyrenet` loads with torch on first trace (`device = cuda if torch.cuda.is_available() else mps if ... else cpu`) and is the only path that imports `transparent_background`/`torch`.

### 3c. Model size summary (docs/resource-requirements.md)

Up to ~775 MB on first use across IS-Net 179 MB, BiRefNet Lite 224 MB, InSPyReNet 368 MB, plus 5 MB for paper detection. RAM peaks (with U2-Net): IS-Net ~2 GB total, InSPyReNet ~6 GB, BiRefNet Lite ~13 GB (docs revised in main: "BiRefNet Lite ~12.5GB tracer"). Minimum 2 GB. All local models require AVX (ONNX Runtime); non-AVX hosts skip U2-Net and local tracers (`onnx_check.is_onnx_available()` checks `/proc/cpuinfo` `flags` for `avx`, else spawns `python -c "import onnxruntime; onnxruntime.get_available_providers()"` as a subprocess probe).

---

## 4. Storage layout, AUTH_SECRET, configurable path

**There is no database / SQLite / migrations** (`docs/usage/backups.md`: "There is no database, no migration step"; repo has zero sqlite references). Everything is JSON + image files under `STORAGE_PATH`.

Default `storage_path = Path("./storage")` relative to the backend working directory (`backend/app/config.py`); env var **`STORAGE_PATH`** (pydantic-settings field `storage_path`; Docker sets `STORAGE_PATH=/app/storage`). `config.py` at import time does `settings.storage_path.mkdir(parents=True, exist_ok=True)` and `ensure_user_dirs(storage_path / "default")` creating `default/{uploads,processed,outputs,tools,bins}` — so the storage root (and `default/`) must be writable **at import/startup**.

Layout (from `docs/usage/backups.md`, `account_store.py`, `secret_box.py`, `config.py`, `auth.md`):

```
<STORAGE_PATH>/
  users.json              # native accounts: hashed credentials ($scrypt$), encrypted 2FA secrets, admin flag; instance-level
  auth_tokens.json        # hashed login tokens + admin API tokens (sha256 hashes only)
  auth_secret             # 2FA-secret encryption key material, mode 0600, only when AUTH_SECRET env is unset
  default/                # the first administrator's storage namespace (named after account's storage_namespace; other accounts get their own dir)
    sessions.json         # in-progress trace sessions
    tools.json            # saved tool definitions
    bins.json             # bin configs
    bin-projects.json     # project groupings/status
    photo-stations.json   # saved photo stations
    uploads/              # original uploaded photos
    processed/            # perspective-corrected images, masks
    outputs/              # generated STL/3MF/zip exports (pruned by retention sweep)
    tools/                # tool thumbnails
    bins/                 # bin preview images
    station-photos/       # photos kept by photo stations
```

- **AUTH_SECRET:** if env `AUTH_SECRET` set (must be ≥32 chars, else startup ValueError), it is used. Otherwise, at first native-mode startup (`main.py` `_ensure_auth_secret`), `get_auth_secret()` creates `<STORAGE_PATH>/auth_secret` with `os.open(..., O_WRONLY|O_CREAT|O_EXCL, 0o600)` and writes `secrets.token_urlsafe(32) + "\n"` (43 URL-safe chars), fsynced; existing file is read back. It AES-256-GCM-encrypts TOTP secrets at rest via HMAC-derived key. `AUTH_SECRET_PREVIOUS` supports rotation. If `AUTH_MODE=open`/`proxy`, no auth_secret is created at startup.
- **Storage path configurable:** yes, `STORAGE_PATH` only (single variable; everything else is a subdir of it). Backups = copy the whole directory (stop the service first for consistency).
- **Export retention:** `STL_RETENTION_HOURS` default `24`; a background task (`retention_loop`) sweeps `outputs` files older than that (first pass immediately at startup); `0` keeps exports forever. Outputs regenerate on next bin visit/export download.
- Temp files: `tempfile.mkstemp` / `NamedTemporaryFile` in store writers (`durable_write.py`: atomic write of JSON in the same directory with fsync of file and directory) and in `ai_tracer.py` masks; these honor `TMPDIR` (writable `/tmp` or systemd `PrivateTmp`).
- File ownership: Docker runs as UID 1000; `PUID`/`PGID` remap at entrypoint. On NixOS, give the service user ownership of the state dir (`StateDirectory=` / `DynamicUser=` both work; storage must be writable by the uvicorn user, and the CLI create-admin command aligns ownership when run as root).

---

## 5. Ports and health endpoint (systemd)

- **Public port in Docker: 3000** (nginx). nginx routes `/api/*` and `/storage/*` to uvicorn on **127.0.0.1:8000** (cwd `/app/backend`, single worker), and everything else to Next.js standalone `node server.js` on **127.0.0.1:3001** (`PORT=3001`, `HOSTNAME=127.0.0.1`).
- **Backend health endpoint:** `GET /health` on the uvicorn port (8000) → `200 {"status":"ok"}`, defined in `backend/app/main.py:190-192`, unauthenticated, no dependencies. This is the right systemd `ExecStart` readiness probe if you run uvicorn directly.
- Other public checks used by CI (`boot-check.sh`): `GET /api/auth/status` (public; returns `{mode, setup_required, authenticated}`) and `GET /login` (Next page, must return HTML) — both answered 2xx through nginx on 3000. Helm chart probes `GET /` on the service port 3000.
- Other non-API endpoints: `/storage/<user_id>/...` (auth-cookie protected in native mode; 401 without login, 403 cross-user).
- Dev (from source, `make dev`): backend `uvicorn app.main:app --reload --port 8000`, frontend `next dev -p 4001`; open http://localhost:4001.

Suggested systemd layout: one unit (or three) with `uvicorn app.main:app --host 127.0.0.1 --port 8000` (no `--workers`), `node server.js` (cwd = standalone dir, `HOSTNAME=127.0.0.1`, `PORT=3001`), nginx listening on 3000 with the same config as Dockerfile (`client_max_body_size 25m`; `/api/` read timeout 120s; `/storage/` and `/` proxies). `ExecStartPost` health check via `/health` or nginx `/api/auth/status`.

---

## 6. Runtime network access besides model download

- **No telemetry, license checks, phone-home, or update checks** in backend or frontend at runtime. `NEXT_TELEMETRY_DISABLED=1` is a build-time env in the Dockerfile (Next telemetry is build/dev-time only).
- **Browser-side Google Fonts**: `frontend/src/app/globals.css` line 1 has `@import url('https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&display=swap');` — the browser will try to fetch fonts.googleapis.com at page load; harmless offline (falls back) but is a non-model runtime network request from the client. Could be stripped/patched for a fully offline build.
- Optional/opt-in providers (none enabled by default; local models are the default tracer when no keys are set):
  - `GOOGLE_API_KEY` / `OPENROUTER_API_KEY` → Gemini via `google-genai` (lazy import) or OpenRouter `https://openrouter.ai/api/v1/chat/completions`
  - `REPLICATE_API_TOKEN` → `https://api.replicate.com/v1`; `FAL_KEY` → `https://fal.run`
  - `TOOL_LABEL_PROVIDER=ollama` → `http://localhost:11434` (local daemon); `openrouter` → `OPENROUTER_URL` (default OpenRouter)
  - `AUTH_MODE` default `native`, `TRACERS` unset with no keys → `["isnet","birefnet-lite","inspyrenet"]` (all local; `isnet` default/first)
- Model weight fetches (only when a file is missing or md5 mismatches) are the only default network use: GitHub release URLs in §3 (rembg uses `certifi` for TLS; transparent-background uses `wget` package). `onnx_check._probe_onnx_subprocess()` spawns a local Python subprocess only.
- Photo stations / browser camera (`PHOTO_STATIONS`, default false) needs HTTPS or localhost in the browser for `getUserMedia`, but no external network.

---

## 7. Existing Nix files, releases, CI tarballs

- **No Nix files** anywhere in the repo (`find . -iname '*.nix' -o -iname 'flake*'` → nothing; root has no `flake.nix`/`default.nix`/`shell.nix`).
- **Releases:** tags up to **0.12.0** (released 2026-12-18), GitHub release has **no assets** (only GitHub's auto-generated source `.tar.gz`/`.zip`). Earlier tags 0.6.0 … 0.11.2 similarly no assets (0.11.2 list empty). `main` is 7 commits ahead of 0.12.0 (`git compare 0.12.0...main`, ahead_by 7, behind_by 0): docs tweaks, cross-spawn/minimatch advisory bump, tool-rename sync, etc.
- **CI workflows (`.github/workflows/`):** `docker-dev.yml` (push to main → multi-arch `linux/amd64,linux/arm64` image to `ghcr.io/tracefinity/tracefinity`, tags `dev`, `dev-<sha>`), `docker-release.yml` (on release published → builds smoke image, checks `APP_VERSION`, runs `test_entrypoint.sh`, `test_nginx_uploads.py`, `boot-check.sh`, then multi-arch push with semver/`latest` tags, then packages/pushes Helm chart to `oci://ghcr.io/tracefinity/charts`), `image-scan.yml` (Trivy), `tests.yml` (backend pytest on py3.12 with `pip install -r requirements.txt pytest`; frontend vitest on node 24 + pnpm 10; workflow node tests), `lint.yml`, `e2e.yml` (Playwright, `E2E_TEST_MODE=1 GOOGLE_API_KEY=mock`), plus repo-automation workflows (`auto-assign.yml`, `scope-retriage.yml`). **Nothing builds a tarball/binary release artifact**; the only distributables are the container image and Helm chart. No `nix` CI.
- `pyproject.toml` is only Ruff config (target py312, line-length 120) — no Python build system/packaging metadata; backend is run from source as `app.main:app`.

---

## 8. Gotchas for headless/offline NixOS systemd with read-only store `/app`

1. **Writable state must be split out explicitly.** `STORAGE_PATH=/var/lib/tracefinity/storage` (or similar), `U2NET_HOME=/var/lib/tracefinity/.u2net` (or a read-only store pre-seed, see §3), `TRANSPARENT_BACKGROUND_FILE_PATH=/var/lib/tracefinity` (so its `.transparent-background/` home is writable), `NUMBA_CACHE_DIR=/var/lib/tracefinity/numba` (or `/tmp`), `HOME=/var/lib/tracefinity`. `config.py` `mkdir`s `STORAGE_PATH`/`default/` at import; systemd `StateDirectory=tracefinity` creates `/var/lib/tracefinity` owned by the service user.
2. **Startup needs `u2netp.onnx` present.** `routes.py` constructs `ImageProcessor()` at import, which calls `rembg.new_session("u2netp")` when AVX is available → downloads from GitHub if missing. Offline and missing ⇒ backend fails to boot. Pre-seed `u2netp.onnx` (4.57 MB, md5 `8e83ca70e441ab06c318d82300c84806`) into `$U2NET_HOME/models/u2netp/` or flat `$U2NET_HOME/`.
3. **Other rembg weights are first-trace downloads.** If `isnet` isn't pre-seeded, the first trace with IS-Net attempts a GitHub download from inside the read-only store → fails. Either pre-seed every tracer listed in `TRACERS` or set `TRACERS=isnet` and pre-seed just `isnet-general-use.onnx`. Reminder: `DEFAULT_LOCAL_TRACERS = [isnet, birefnet-lite, inspyrenet]`; set `TRACERS=isnet` explicitly to avoid torch/transparent-background entirely (isnet+birefnet-lite use ONNX Runtime only; only `inspyrenet` needs torch and its writable `.transparent-background` dir).
4. **`transparent-background` cannot use a read-only home.** It always `mkdir`s `<cfg>/.transparent-background` and copies `config.yaml`, even when `ckpt_base.pth` exists. Point `TRANSPARENT_BACKGROUND_FILE_PATH` at writable state and copy/symlink `ckpt_base.pth` there (md5 `d692e3dd5fa1b9658949d452bebf1cda`, 367,520,613 B) to avoid the wget download.
5. **Next.js standalone layout:** `server.js` lives at the standalone root; you must place `.next/static` at `<root>/.next/static` and `public/` at `<root>/public` beside it (Dockerfile does this; a bare `cp .next/standalone` misses both). `server.js` binds `HOSTNAME` and `PORT`; **systemd sets `$HOSTNAME`** for services, so set `Environment=HOSTNAME=127.0.0.1` and `PORT=3001` explicitly (Docker's fix for the same issue). No `next/image` usage exists in `frontend/src`, but the Dockerfile `chmod -R 777 /app/.next` exists because Next may write cache under `<distDir>/cache` at runtime; run from a writable copy of the standalone tree (e.g. `ExecStartPre` rsync/cp to `$STATE/app`) or bind/symlink `.next/cache` to a writable dir if you hit EROFS/read-only errors. Native bits in the standalone `node_modules` (sharp/@img/sharp-linux-x64 0.35.5, @next/swc-linux-x64-gnu 16.4.5) are glibc prebuilds: use `autoPatchelfHook` / `patchelf` or a glibc-based node from nixpkgs; Node 24 required by Next 16 (`engines.node >=20.9.0`; README says 24+).
6. **`BACKEND_URL` is build-time.** `next.config.js` rewrites are compiled into `server.js`. Build with default (`http://localhost:8000`) and run uvicorn on 127.0.0.1:8000 (or rebuild with `BACKEND_URL` set). `NEXT_PUBLIC_API_URL` must be empty **at build time** for relative URLs; setting it at runtime does nothing.
7. **Single uvicorn worker only.** In-memory JSON stores + process-local locks; no `--workers`. All state must live on one consistent `STORAGE_PATH` (no shared storage between instances; Helm chart also says single replica).
8. **AVX required for ONNX Runtime/local tracers.** `onnx_check.is_onnx_available()` reads `/proc/cpuinfo` flags for `avx` (WSL2 usually exposes host flags; verify before relying on local tracing). Without AVX, local tracers are unavailable and U2-Net is skipped (backend still runs and paper detection falls back to OpenCV-only); `onnxruntime` import can SIGILL on non-AVX CPUs, hence the subprocess probe. Force CPU provider: `TRACEFINITY_ONNX_PROVIDER=cpu` (avoids importing CUDA paths; `auto` picks CUDA only if an onnxruntime build exposes CUDAExecutionProvider).
9. **Memory:** IS-Net+U2-Net floor ~2 GB; set systemd `MemoryMax` ≥3G for isnet-only, higher for other tracers (docs recommend `--memory=3g` for isnet, 8g InSPyReNet, 16g BiRefNet Lite). `STL_GENERATION_CONCURRENCY=1` on constrained hosts; `STL_RETENTION_HOURS=24` default prunes `outputs/`.
10. **Reverse proxy parity:** if you keep nginx, replicate `client_max_body_size 25m` (default `MAX_UPLOAD_MB=20`), `proxy_read_timeout 120s` on `/api/` for STL generation, WS upgrade headers for `/` (Next dev/HMR uses them; production may not need, but copy it). If you expose only the Next server (port 3001/3000) and skip nginx, its built-in rewrites still proxy `/api` and `/storage` to `localhost:8000`, but you lose the 25 MB body cap and 120 s timeout knobs.
11. **Auth/headless:** native mode (default) opens first-run `/setup` on a fresh storage dir; for unattended provisioning set `AUTH_SETUP_ENABLED=false` and create the admin with `cd /app/backend && python -m app.cli create-admin --email you@example.com` (password read from stdin when stdin is not a TTY, or `--password-hash` to import a bcrypt/`$scrypt$` hash; flags `--id`, `--storage-namespace`, `--totp-secret`, `--backup-code-hash`). The CLI runs with the same `STORAGE_PATH` and aligns ownership when run as root. `AUTH_MODE=open` (no auth) is allowed only on storage without native accounts, and `CORS_ORIGINS=*` is refused under native auth. `AUTH_SECRET` env (≥32 chars) overrides the generated `{storage}/auth_secret` file; if unset it is written on first native startup and must be backed up (losing it makes stored 2FA secrets undecryptable).
12. **Env/config file:** pydantic-settings reads `.env` from the **backend working directory** (`env_file=".env"`), so either set `WorkingDirectory=` to the backend dir and use `EnvironmentFile=`, or pass explicit `Environment=`; empty env vars are ignored (`env_ignore_empty=True`), so `FOO=` falls back to default. Useful vars: `STORAGE_PATH`, `TRACERS`, `TRACEFINITY_ONNX_PROVIDER=cpu`, `APP_VERSION` (shown in settings popover; `SHOW_APP_VERSION=false` hides and makes the version endpoint 404), `LOG_LEVEL`, `MAX_UPLOAD_MB`, `MAX_IMAGE_PIXELS` (default 64,000,000), `STL_GENERATION_CONCURRENCY`, `STL_RETENTION_HOURS`, `PHOTO_STATIONS` (default false), `AUTH_MODE`, `AUTH_SECRET`, `AUTH_COOKIE_SECURE`, `AUTH_COOKIE_DOMAIN`, `CORS_ORIGINS` (JSON array), `AUTH_LOGIN_RETURN_ORIGINS` (frontend, JSON array, read at request time).
13. **Frontend read-only runtime env:** only `AUTH_LOGIN_RETURN_ORIGINS` is read at request time by the Next server (`login/page.tsx`, `export const dynamic = 'force-dynamic'`). Everything else frontend-side is client-side public env inlined at build.
14. **HEIC and image libs:** `pillow-heif` must be importable for HEIC uploads (`image_ingest.py` registers the opener at import, silently skips if ImportError); `opencv` (`cv2`) is imported at startup via `rembg`/`image_processor`/`ai_tracer`; OpenCV needs its shared libs (Docker installs `libgl1`, `libglib2.0-0`, `libsm6`, `libxext6`, `libxrender1`); nixpkgs `opencv4` handles this.
15. **Numba cache:** rembg imports `pymatting` → `numba` at startup (`rembg/bg.py` imports `estimate_alpha_cf` etc.). With `HOME` read-only, numba's default cache (`~/.cache/numba`) fails; Docker sets `NUMBA_CACHE_DIR=/tmp/numba_cache`. Set it to a writable path.
16. **No SQLite — don't look for one.** All JSON stores are read at startup into memory and written atomically with fsync; live edits by hand while the service runs will be overwritten — stop the service before restoring/editing `users.json` etc. (docs backup guidance: stop, copy, restart).

---

## Key source references (repo paths)

- `Dockerfile` (root), `backend/Dockerfile`, `docker-entrypoint.sh`, `docker-compose.yaml`, `Makefile`, `.env.example`, `pyproject.toml`
- `backend/requirements.txt`, `backend/requirements-gpu.txt`
- `frontend/package.json`, `frontend/pnpm-lock.yaml`, `frontend/next.config.js`, `frontend/src/lib/api.ts`, `frontend/src/app/login/page.tsx`, `frontend/src/app/globals.css`, `frontend/.npmrc`, `frontend/pnpm-workspace.yaml`
- `backend/app/main.py`, `backend/app/config.py`, `backend/app/api/routes.py`, `backend/app/api/auth_routes.py`, `backend/app/cli.py`
- `backend/app/services/ai_tracer.py`, `backend/app/services/image_processor.py`, `backend/app/services/tracer_registry.py`, `backend/app/services/onnx_check.py`, `backend/app/services/ort_runtime.py`, `backend/app/services/secret_box.py`, `backend/app/services/account_store.py`, `backend/app/services/output_retention.py`, `backend/app/services/stl_generator_manifold.py`, `backend/app/services/image_ingest.py`
- `docs/resource-requirements.md`, `docs/auth.md`, `docs/tool-naming.md`, `docs/usage/backups.md`, `docs/gotchas.md`, `docs/architecture.md`, `docs/stl-generation.md`, `docs/usage/photo-stations.md`
- `.github/workflows/docker-release.yml`, `.github/workflows/docker-dev.yml`, `.github/workflows/tests.yml`, `.github/scripts/boot-check.sh`, `chart/values.yaml`
- External: PyPI JSON for `rembg==2.0.94` wheel (`rembg/sessions/base.py`, `rembg/sessions/*.py`, `rembg/download.py`), `transparent-background==1.3.4` wheel (`transparent_background/Remover.py`, `config.yaml`), GitHub release asset HEAD responses for sizes, npm registry (`next@16.4.5`, `pnpm@10.29.2`), GitHub API releases/compare.

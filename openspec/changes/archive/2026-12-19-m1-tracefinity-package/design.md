# Design — m1-tracefinity-package

## Decisions

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | Build from source at tag `0.12.0` (rev `9794bce`): nixpkgs python env + Next standalone from the pnpm lockfile. | Container image (no setuid, rootless podman fails at newuidmap); upstream tarball (none exists; releases carry no assets). | If the Next standalone cannot run from a writable copy of the store tree, fall back to serving the static export from nginx and dropping node from the topology. **Not falsified:** the launcher copies the 44 MB standalone tree into `$DATA/app` when the store path changes and `server.js` runs from there. |
| D2 | Tracers `isnet,birefnet-lite`; CPU provider. No torch, no `inspyrenet`. | Default upstream list (needs `transparent-background`, absent from nixpkgs); CUDA (no NVIDIA GPU); MIGraphX (Tracefinity does not register it). | If `isnet` cannot trace the fixture, revisit. **Not falsified:** `isnet` traced in 0.8 s, one 99-point polygon. |
| D3 | Model weights are FODs (sha256 pinned, md5 cross-checked against the upstream table), seeded into `$DATA/.u2net/models/<name>/<name>.onnx` plus the legacy flat link. | Let rembg download at first use (fails offline, not pinned); bake into the package (store is read-only; rembg checks md5 on every load). | sha256/md5 mismatch at pin time. **Not falsified.** |
| D4 | Launcher is one `writeShellApplication` that runs the three processes as children, waits on the first to exit and kills the group on exit; it reports serving only when all three ports are open. | supervisord (an extra daemon in the store, no benefit for a foreground launcher); three systemd units (that is M7). | Ports already in use, or a leftover process after exit. **Not falsified:** sandbox e2e asserts no uvicorn/nginx/server.js survives SIGTERM. |
| D5 | nginx stays in the topology because it carries `client_max_body_size 25m` and the 120 s `/api/` timeout; `/health` is proxied to the backend. | Next alone (its rewrites proxy `/api` but with default 1 MB body cap and no timeout knobs). | Uploading the 224 KB fixture was buffered to disk by nginx; no 413. **Not falsified.** |
| D6 | **Python 3.13, not upstream's 3.12.** The channel's default is 3.14 and its `python313` closure is fully substituted from cache.nixos.org, while `python312` artifacts (onnxruntime, opencv, scikit-image, pymatting…) are not built by Hydra for this pin and compile from source — measured: the 3.12 env build ran for >25 min and OOM-killed the 15 GB WSL guest twice. | python312 (source builds; OOM); python314 (upstream wheels require <4.0,>=3.12 but rembg pins numpy>=2.5.5 — untested, and 3.13 is the validated neighbour). | If any module fails to import on 3.13 (checked by `checks.unit-backend-imports`). **Not falsified:** all 14 modules import, rembg 2.0.85, onnxruntime 1.27.1. |

## Measurements (from the sandbox e2e on the delivering commit)

- Frontend standalone output: 44 MB (`server.js`, `node_modules`, `.next/static`, `public`).
- Backend env: python3.13.16 env with onnxruntime 1.27.1, rembg 2.0.85, opencv 4.13.0, numpy 2.5.3, manifold3d 3.5.4, trimesh 5.1.1, shapely 2.1.2. No torch, no `transparent-background`, no `google-genai`.
- Weights: u2netp 4.6 MB, isnet-general-use 179 MB, birefnet-general-lite 224 MB (three FODs, md5 verified against upstream).
- Trace: `isnet`, 0.8 s in the sandbox, 1 polygon, 99 points; corrected-image scale 0.1790 mm/px; bounding box 533 × 769 px = 95.4 × 137.7 mm against the fixture's drawn 96 × 138 mm (0.6 % and 0.2 % error — paper-corner calibration + model edge).
- Bin generate: STL 1,606,384 bytes, 31,744 welded faces, watertight at a 0.01 mm weld (the traced outline carries a 0.0009 mm micro-edge; unwelded, two edges are shared by four faces — a property of the trace, not of the bin).
- Runtime writes: none needed inside the store path; the launcher copies Next to `$DATA/app`, numba cache and `HOME` to `$DATA/…`.

## Open notes for later milestones

- `birefnet-lite` is packaged but not exercised by the e2e (13 GB RSS risk in the 15 GB guest; documented in `docs/usage-tracefinity.md`, the user can pick it in the UI).
- The first-run setup page is the provisioning path; a systemd unit (M7) would want `AUTH_SETUP_ENABLED=false` + `python -m app.cli create-admin`.
- Upstream's `frontend/src/app/globals.css` imports a Google Fonts stylesheet; harmless offline (falls back).

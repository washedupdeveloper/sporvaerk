# Design — m1-tracefinity-package

## Decisions

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | Build from source at tag `0.12.0`: nixpkgs python312 env + Next standalone from the pnpm lockfile. | Container image (no setuid, rootless podman fails at newuidmap); upstream tarball (none exists; releases carry no assets). | If the Next standalone cannot be patched to run from a read-only store path, fall back to serving the static export from nginx and dropping node from the topology. |
| D2 | Tracers `isnet,birefnet-lite`; CPU provider. No torch, no `inspyrenet`. | Default upstream list (needs `transparent-background`, absent from nixpkgs); CUDA (no NVIDIA GPU); MIGraphX (Tracefinity does not register it). | If `isnet` cannot trace the fixture photo at all, revisit; `birefnet-lite` is the next model to try, already packaged. |
| D3 | Model weights are FODs (sha256 pinned, md5 cross-checked against the upstream table), seeded into `$DATA/.u2net/models/<name>/<name>.onnx`. | Let rembg download at first use (fails offline, not pinned); bake into the package (the store path is read-only and rembg checks md5 on every load). | `nix path-info` or the check's `sha256sum` disagreeing with the pinned hash. |
| D4 | Launcher is one `writeShellApplication` that runs the three processes as children, waits on the front one and kills the group on exit. | supervisord (an extra daemon in the store, no benefit for a foreground launcher); three systemd units (that is M7). | Ports already in use, or a leftover process after the launcher exits. |
| D5 | nginx stays in the topology because it carries `client_max_body_size 25m` and the 120 s `/api/` timeout. | Next alone (its rewrites proxy `/api` but with default 1 MB body cap and no timeout knobs). | Uploading the fixture (> 1 MB) fails through Next alone. |

## Measurements (to be filled as tasks land)

- Python env size, node_modules size, build wall time.
- e2e trace time with `isnet` on the fixture photo, RAM high-water mark.
- Whether the standalone server writes under its own directory at run time (D1 falsifier).

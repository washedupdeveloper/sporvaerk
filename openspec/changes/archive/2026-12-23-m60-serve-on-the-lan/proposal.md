# Proposal — m60-serve-on-the-lan

## Why

The owner could not open the UI on his phone: the launcher binds nginx to `127.0.0.1`
unconditionally, so no other device on the network can reach it, and the host firewall would
still stop it. Mirrored WSL networking already puts the guest on the host's LAN address
(`192.168.0.100`), so the missing piece is a way to make nginx listen beyond loopback — and a
guard so that doing so cannot silently expose an unauthenticated library.

## What Changes

- `nix/tracefinity-launcher.sh`: `--host ADDR` (default `127.0.0.1`), an IPv4 literal; nginx
  `listen ${HOST}:${PORT}`; startup line names the address; uvicorn and Next stay on loopback.
- `nix/tracefinity-module.nix`: `host` option (default `127.0.0.1`) and `authSetupEnabled`
  (default `true` → `AUTH_SETUP_ENABLED`), `ExecStart` passes `--host`; assertions refuse
  `host != 127.0.0.1` while `authMode` is `open` and while `authSetupEnabled` is true.
- tests: `unit-nixos-module` asserts the default `--host 127.0.0.1`, the `0.0.0.0` unit under
  native auth with setup closed, and that both refusals fire; `tracefinity-surface` checks the
  help lists `--host` and bad values are refused; `e2e.sh` boots twice — default config is
  loopback-only, `--host 0.0.0.0` writes `listen 0.0.0.0` and `/health` still answers.
- docs: a "Reach the UI from another device" section with the one-time firewall rule.

## Impact

Default behaviour is unchanged (`127.0.0.1`, open auth). Serving to the LAN requires native
auth with setup closed; in `open` mode (no login) the build refuses `0.0.0.0`, so the library is
never handed to the network without a login. Plain HTTP: the camera capture on a phone needs
HTTPS or localhost, so photo upload works and live capture does not.

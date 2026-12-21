# Tasks — m17-app-logo

- [x] 1.1 Derive the icon set from the supplied logo into `assets/logo/` (`favicon.ico` 16/32/48, `favicon-32.png`, `icon-96.png`, `apple-touch-icon.png`, plus `logo-source.jpg`).
- [x] 1.2 Patch `patches/tracefinity-logo-sporvaerk.patch`: layout.tsx icon links + header img `icon-96.png`, delete `frontend/public/favicon.svg`; add it to `src`'s patch list.
- [x] 1.3 `nix/tracefinity.nix`: `frontendSrc` installs the four icons into `public/`; `tracefinity-surface` greps `icon-96.png`, asserts the icon files exist and `favicon.svg` is gone.
- [x] 1.4 e2e: served HTML links, asset magic bytes, old icon 404.
- [x] 1.5 docs, DECISIONS, MILESTONES M17, spec delta; gate green; archived.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Patch chain applies | `patch -p1` bin-layout → brand → logo on the upstream+stadium source | all rc=0; `favicon.svg` deleted |
| Surface proof | `nix build .#checks.x86_64-linux.tracefinity-surface -L` | PASS — "the sporvaerk brand and logo shipped", icon files present, favicon.svg absent |
| e2e proof | `nix build .#checks.x86_64-linux.e2e-tracefinity -L` | all scenarios passed: `the page carries the sporvaerk logo`, `the favicon is served`, `the header logo is served`, `the touch icon is served`, `the old favicon is gone` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |

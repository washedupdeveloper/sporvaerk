# Design — m17-app-logo

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The logo stays a **raster icon set derived from the supplied JPEG** (squared on the short axis with the sampled background `#1b1b1a`, then resized with Lanczos), not an SVG rediscovery. | Tracing the image to an SVG (the textured tile and soft shadows are part of the look and would be lost or bloat the SVG); shipping the raw 622x593 JPEG (not square; browsers crop/stretch icons). | `icon-96.png` / `favicon.ico` view clean at 24 px; served bytes start with PNG/ICO magic |
| D2 | The **icon assets live in the repo** under `assets/logo/` and `frontendSrc` copies four of them into `public/`; the patch only edits `layout.tsx` and deletes `favicon.svg`. | Base64 PNGs inside the patch (huge diff, unreadable); keeping the original only in the store (not reproducible from the repo). | `patch -p1` chain applies (rc=0); `tracefinity-surface` finds the files in the built `public/` |
| D3 | Icons: `favicon.ico` (16/32/48), `favicon-32.png`, `icon-96.png` (24 CSS px header at 4x), `apple-touch-icon.png` (180). No webmanifest. | A `manifest.webmanifest` + installable PWA (scope creep; nothing asks for install). | e2e `the page carries the sporvaerk logo`; `tracefinity-surface` PASS |
| D4 | The **upstream `favicon.svg` is deleted** (patch marks it deleted) and the layout no longer references it. | Leaving it in `public/` unreferenced (a stale mark served at `/favicon.svg`). | e2e `the old favicon is gone` (404); surface `test ! -e public/favicon.svg` |
| D5 | `install -m 0644` after `chmod -R u+w` in `frontendSrc` copies the icons in — **the `chmod` must come first**, since `cp -r` from the store copies read-only modes. | Copying before the chmod (first build failed with `Permission denied` on `public/favicon.ico`). | `nix build .#checks.x86_64-linux.tracefinity-surface` success |

## Notes

- The supplied original is kept as `assets/logo/logo-source.jpg` for provenance; nothing
  serves it.
- Background colour is sampled from the image's outer ring (mean `#1b1b1a`) so the square pad
  on the short axis is invisible.
- `logo-source.jpg` is 87 KB, below the repo's 512 KB `check-added-large-files` limit.

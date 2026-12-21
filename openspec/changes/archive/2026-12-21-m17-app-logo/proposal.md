# The app carries the sporvaerk logo

## Why

The header brand and the browser tab still show the upstream Tracefinity mark (`favicon.svg`,
a node graph). Storm supplied a sporvaerk logo — an off-white wrench inside a dotted arc and a
clockwise arrow on a dark textured tile — and wants it as the app's logo everywhere the
browser shows one.

## What Changes

- New `patches/tracefinity-logo-sporvaerk.patch`: `frontend/src/app/layout.tsx` links
  `favicon.ico`, `favicon-32.png` and `apple-touch-icon.png` instead of `favicon.svg` and
  shows `icon-96.png` in the header; `frontend/public/favicon.svg` is deleted.
- `assets/logo/`: the derived icon set (`favicon.ico` 16/32/48, `favicon-32.png`,
  `icon-96.png` for the 24 px header mark, `apple-touch-icon.png` 180) plus the supplied
  original as `logo-source.jpg`. `nix/tracefinity.nix` copies the four icons into the
  frontend's `public/` and adds the patch to the patch list.
- checks: `tracefinity-surface` asserts the icon files are in the built frontend, the header
  references `icon-96.png`, and `favicon.svg` is gone; `tests/e2e-tracefinity.py` checks the
  served HTML links and that the three assets answer 200 with the right magic bytes while
  `/favicon.svg` answers 404.
- docs `docs/usage-tracefinity.md`, DECISIONS, MILESTONES M17, spec delta.

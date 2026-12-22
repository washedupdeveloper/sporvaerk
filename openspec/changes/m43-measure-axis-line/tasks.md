# Tasks — m43-measure-axis-line

- [x] 1.1 `lib/toolOutline.ts`: `toolExtremes` puts both ends on the axis centre line; `outlinePath` removed.
- [x] 1.2 `lib/toolOutline.test.ts` (unbalanced-rim collinearity test; outlinePath test dropped); `ReferenceScaleEditor.test.tsx` (the axis guide line joins the two ends).
- [x] 2.1 `ImageHandleEditor.tsx`: straight dashed axis guide + crosshair markers; the dotted rim is gone.
- [x] 2.2 patch regenerated; `nix/tracefinity.nix` bundle marker `tool-outline` → `tool-axis`.
- [x] 2.3 docs `docs/usage-tracefinity.md`, `MILESTONES.md`.
- [x] 2.4 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L --no-link` | 35 files / 272 passed |
| Real photo geometry | `/tmp/m43_probe/probe_alpha_photo.py` on the uploaded PNG (alpha, 1400 px work image) | old ends 119.8 px apart, new ends 0 px apart; tip (1353, 486), back (47, 486); axis 0° |

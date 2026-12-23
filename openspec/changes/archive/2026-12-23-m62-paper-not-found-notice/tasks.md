# Tasks — m62-paper-not-found-notice

- [x] 1.1 Spec delta: a photo whose paper was not found says the handles are a guess; the
  phone camera-app path is told to leave a gap around the sheet.
- [x] 1.2 `lib/constants.ts`: `PAPER_NOT_FOUND_TITLE`, `PAPER_NOT_FOUND_BODY`, `SHEET_GAP_HINT`.
- [x] 1.3 `app/trace/[id]/page.tsx`: the notice on the corners step (paper scale mode only);
  `redetectCorners` records `detected_corners` so the notice drops.
- [x] 1.4 `app/trace/page.tsx` and `components/ImageUploader.tsx`: `SHEET_GAP_HINT` where the
  camera app is offered.
- [x] 1.5 Tests: `app/trace/[id]/page.test.tsx` +5, `app/trace/page.test.tsx` +1 (and the
  camera-app test asserts the hint), `ImageUploader.test.tsx` +1.
- [x] 1.6 Surface check greps the notice and the hint in the compiled bundle.
- [x] 1.7 docs `usage-tracefinity.md`, `MILESTONES.md` M62, `DECISIONS.md` row.
- [x] 1.8 Gate green, archived, committed, pushed, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Corners step: notice when nothing was detected; silent when detected or from a station; Redetect drops it; measure mode silent | `pnpm exec vitest run "src/app/trace/[id]/page.test.tsx"` | 36 passed |
| Capture page: the gap hint on the camera-app path, absent with a live camera | `pnpm exec vitest run src/app/trace/page.test.tsx` | 36 passed |
| Uploader phone card: the gap hint | `pnpm exec vitest run src/components/ImageUploader.test.tsx` | 6 passed |
| Types | `pnpm exec tsc --noEmit` | TSC=0 |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; tracefinity-frontend-tests 55 files / 458 tests; tracefinity-surface PASS |
| Live | phoenix `flake.lock` → `348d3b0` (`457a241`); `nixos-rebuild switch` | system `bf34k2yidj66d3kazqcy5sji9yybr8yj`; `sporvaerk-tracefinity` active; `ss` → `LISTEN 0.0.0.0:42069`; `/health` 200; `/api/auth/status` → `{"mode":"native","setup_required":false,"authenticated":false}`; served chunk `07x88g0dkvaw3.js` carries `Leave a small gap of table around the sheet` and `find the paper in this photo`, md5 `5eed554c8c18777bbace2177a4b7b039` equal to the store build |

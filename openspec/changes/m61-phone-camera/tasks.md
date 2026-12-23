# Tasks — m61-phone-camera

- [x] 1.1 Spec delta: the phone's camera app takes the photo (uploader and capture page).
- [x] 1.2 `lib/camera.ts`, `components/CameraInput.tsx`, `hooks/useCameraApp.ts`.
- [x] 1.3 `ImageUploader`: Take photo beside Upload photo where `prefersCameraApp()`.
- [x] 1.4 `app/trace/page.tsx`: skip `startCamera()`, Take photo replaces Start camera / Capture
  (and Skip to Save in the loop flow), EXIF note and placeholder copy.
- [x] 1.5 Tests: `lib/camera.test.ts` (6), `CameraInput.test.tsx` (4), `ImageUploader.test.tsx`
  +2, `app/trace/page.test.tsx` +3; all four files in the vitest list.
- [x] 1.6 Surface check greps `capture:"environment"` and `No live preview` in the bundle.
- [x] 1.7 docs `usage-tracefinity.md`, `MILESTONES.md` M61, `DECISIONS.md` row.
- [x] 1.8 Gate green, archived, committed, pushed, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| camera.ts units: live camera needs a secure context, touch + no live camera → camera app | `pnpm exec vitest run src/lib/camera.test.ts` | 6 passed |
| CameraInput hands the shot over and clears the field | `pnpm exec vitest run src/components/CameraInput.test.tsx` | 4 passed |
| Uploader offers Take photo on a phone, upload photo still opens the library picker | `pnpm exec vitest run src/components/ImageUploader.test.tsx` | 5 passed |
| Capture page: no getUserMedia, no Start camera, photo uploads with the station, Skip to Save works | `pnpm exec vitest run src/app/trace/page.test.tsx` | 35 passed |
| Types | `pnpm exec tsc --noEmit` | TSC=0 |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; unit-tracefinity-frontend 55 files / 451 tests; tracefinity-surface PASS; e2e all scenarios passed |

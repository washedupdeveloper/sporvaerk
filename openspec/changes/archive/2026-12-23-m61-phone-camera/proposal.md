# Proposal — m61-phone-camera

## Why

The phone reaches the UI over plain HTTP (`http://192.168.0.100:3000`), where the browser
withholds `navigator.mediaDevices` because the page is not a secure context. On the uploader
the only action left was the library picker; on the capture page "Start camera" answered
"Camera capture requires localhost or HTTPS in Chrome and Edge", so the phone could not take a
photo at all. A `<input type="file" accept="image/*" capture="environment">` needs no secure
context: the phone opens its own camera app, and the shot comes back as a normal file upload.

## What Changes

- `frontend/src/lib/camera.ts` (new): `canOpenLiveCamera()` (secure context **and**
  `getUserMedia`), `isTouchPointer()` (`(pointer: coarse)`) and `prefersCameraApp()` —
  a finger pointer with no live camera.
- `frontend/src/components/CameraInput.tsx` (new): a hidden
  `input[type=file][accept="image/*"][capture="environment"]` behind a button; picking a shot
  hands the File over and clears the field so the same photo can be taken again.
- `frontend/src/hooks/useCameraApp.ts` (new): the browser answer, settled in an effect so the
  server render and hydration agree.
- `ImageUploader`: on such a device the card offers **Take photo** (the camera app) beside the
  library **Upload photo**; on a desktop, or with a live camera, the actions are unchanged.
- `app/trace/page.tsx`: the capture page skips `startCamera()` when the browser has no
  `getUserMedia`, hides **Start camera** and puts **Take photo** in its place (sidebar and
  bottom bar, including **Skip to Save** in the loop flow); the EXIF note reads that a camera
  app photo keeps its EXIF so the camera distance check runs.
- tests: `src/lib/camera.test.ts`, `src/components/CameraInput.test.tsx`,
  `ImageUploader.test.tsx` +2, `app/trace/page.test.tsx` +3 — all four files added to the
  `unit-tracefinity-frontend` list.

## Impact

Desktop behaviour is unchanged: the camera button appears only where the live camera cannot
open and the pointer is coarse. A camera-app photo is uploaded as a file (the station still
applies server-side); there is no live preview and no capture-area drafting on the phone.

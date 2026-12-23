# Design — m61-phone-camera

## The camera app is a file input

`capture="environment"` on a file input is honoured by mobile browsers and ignored by desktop
ones (they show the file dialog), so the button is offered only where the live camera cannot
run and the pointer is a finger (`prefersCameraApp()`). The original file is uploaded —
`uploadImage` sends the File untouched — which is why the EXIF note changes on the phone: a
camera app photo keeps its EXIF (focal length), so the camera distance check runs, unlike a
live frame drawn to a canvas.

## One rule, two call sites

`lib/camera.ts` owns the answer (`canOpenLiveCamera`, `isTouchPointer`, `prefersCameraApp`);
`components/CameraInput.tsx` owns the input and its clearing; `hooks/useCameraApp.ts` is the
effect-settled boolean both pages read, because `matchMedia` and `getUserMedia` are browser
facts the server render cannot see. The capture page also reads `prefersCameraApp()`
synchronously in `checkAvailability` so it never calls `startCamera()` on a phone.

## Not offered

No PWA manifest, no service worker, no HTTPS: the camera app needs none of them, and the
firewall / login steps are the owner's (see M60).

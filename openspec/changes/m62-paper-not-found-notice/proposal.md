# Proposal — m62-paper-not-found-notice

## Why

A phone photo that fills the frame edge to edge is refused by the corner detector: the guard
drops any candidate whose box comes within 2% of the picture's border (45 px on a 2268-px
side; 90 px in the bright-region path). Measured on the owner's phone upload (4032×2268,
session `126e725b`): the sheet's bottom edge sits 38 px from the frame, so
`detect_paper_corners` returned `None`, `corner_source` was `none`, and the editor silently
painted the assumed 10% inset quad as if it had been detected — 740 px off on the right edge.
The app said nothing about the miss, and the phone's camera-app path gave no framing hint
before the shot.

## What Changes

- `frontend/src/lib/constants.ts`: the copy lives once — `PAPER_NOT_FOUND_TITLE`,
  `PAPER_NOT_FOUND_BODY`, `SHEET_GAP_HINT`.
- `app/trace/[id]/page.tsx`: on the corners step, in the paper scale mode, a session with no
  detected corners and no station shows a warning notice that the four handles are a guess —
  drag them onto the paper's corners, or retake with a small gap of table around the sheet.
  Redetect now records `detected_corners` on the session, so a successful redetect drops it.
- `app/trace/page.tsx`: the capture page shows `SHEET_GAP_HINT` above **Take photo** for the
  camera-app path (a phone without a live camera).
- `components/ImageUploader.tsx`: the phone card shows the same hint under its actions.

## Impact

Frontend only. No detector threshold changed and no measurement is altered: the corners step
just stops presenting an assumption as a detection. Desktop with a live camera is unchanged.

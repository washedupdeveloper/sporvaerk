# Design — m62-paper-not-found-notice

## What counts as "assumed"

The editor paints `insetQuad` when the session holds no corners. The server records what the
detector saw in `detected_corners`, separately from `corners` (which a station may supply):
`cornersAssumed = session !== null && !session.detected_corners?.length && !session.station_id`.
So a detected or station-sourced quad stays silent, a manual redetect clears the notice (it
writes `detected_corners`), and the reference (measure) scale mode — which never uses paper
corners — does not show it.

## Why a notice, not a detector change

Replayed on the stored file, relaxing the frame guard is not a one-line win: the 2% close
merges specks at the bottom row, the `minAreaRect` overshoots to y=2338 and the bottom
corners land 40–50 px from the truth, versus ≤8 px for all five fixture photos. A detector
change must rework the closing kernel and is its own change; the immediate defect is that the
app presented a guess as a detection. Telling the truth costs a retake; an unmarked wrong
quad costs the scale of the whole trace.

## One copy, three surfaces

The three strings sit in `lib/constants.ts`. The corners step renders the notice as an
`Alert variant="warning"` only on `step === 'corners' && scaleMode === 'paper'`; the capture
page and the uploader render `SHEET_GAP_HINT` only where the camera app is offered
(`cameraApp`), so a desktop with a live camera sees neither.

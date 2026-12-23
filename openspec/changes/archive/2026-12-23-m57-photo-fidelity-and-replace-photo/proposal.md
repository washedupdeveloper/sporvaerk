# Proposal — m57-photo-fidelity-and-replace-photo

## Why

The owner asked for as little compression as possible on the photo as it enters the browser,
and for a way to upload another photo instead of the one already chosen, without leaving the
session. Today the page's upload passes the File untouched, but the server: caps the long
edge at 2048 px (a 12 MP phone photo arrives at half resolution), re-encodes any EXIF-rotated
or cropped JPEG at quality 90 with 4:2:0 chroma, and writes the corner-corrected photo — the
one every measurement reads — back as a lossy JPEG. And once a photo is picked there is no
control on the trace page to pick a different one.

## What Changes

- `backend/app/services/image_ingest.py`: `JPEG_REENCODE_QUALITY = 95`,
  `JPEG_REENCODE_SUBSAMPLING = 0` (4:4:4); an upload that needs no change still comes back
  byte-for-byte.
- `backend/app/services/image_processor.py`: the corrected photo is written as PNG (lossless)
  whatever the upload's suffix.
- `backend/app/constants.py`: `MAX_UPLOAD_DIM = 4096` (moved from `routes.py`, still the
  routes module's name); a 4032 px phone photo is no longer downscaled.
- `frontend/src/app/trace/[id]/page.tsx`: a **Choose another photo** button in the sidebar at
  every step — picks a file, uploads it, carries the station and the `loop` query, opens the
  new session; a session that already has outlines asks first (confirm modal, **Replace
  photo** / **Keep this photo**).
- tests: `tests/test_tracefinity_photo_fidelity.py` (7), `page.test.tsx` +4,
  `lib/api.test.ts` +1.
- docs: a "Photo fidelity on the way in" section; `MILESTONES.md` M57; `DECISIONS.md` row.

## Impact

- No geometry change. A newly uploaded / corrected photo is larger on disk (PNG corrected
  image, 4096 long edge) and the upload limit stays 20 MB (`max_upload_mb`), the nginx body
  cap 25 MB. The mask model still reads at most `MAX_MASK_DIM` (2048 px) of the photo.
- `MAX_UPLOAD_DIM` keeps its name on `app.api.routes`, so upstream tests that read or
  monkeypatch `routes.MAX_UPLOAD_DIM` are unaffected.

## Out of scope

- Lossless JPEG rotation (jpegtran) for an EXIF-rotated upload: the re-encode is still made,
  at the top quality instead of q90 4:2:0.
- Raising `MAX_MASK_DIM` (the model's 2048 px tier).

# Design — m57-photo-fidelity-and-replace-photo

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | JPEG re-encode at `quality=95, subsampling=0` (4:4:4) via `JPEG_REENCODE_QUALITY` / `JPEG_REENCODE_SUBSAMPLING` in `image_ingest.py`. | Keeping q90 4:2:0 (the old default; half chroma resolution); q100 (larger for no visible gain); PNG for every upload (breaks the upload's own format and triples a photo's size). | `test_a_jpeg_re_encode_keeps_full_chroma_and_the_top_quality` (Pillow sampling 0, quantisation equals a `quality=95, subsampling=0` reference), `test_an_exif_rotated_photo_is_re_encoded_at_that_quality`. |
| D2 | The corrected photo is always written `_corrected.png` (lossless) and `encode_image(corrected, ".png")`; the upload's suffix no longer decides. | Keeping `base.suffix` (a JPEG upload got a q90 JPEG before any measurement read it). | `test_the_corrected_photo_is_stored_lossless_even_from_a_jpeg_upload` (path ends `_corrected.png`, PIL format PNG). |
| D3 | `MAX_UPLOAD_DIM = 4096` moved to `app/constants.py` and imported into `routes` (name preserved). 4096 keeps a 12 MP phone photo (4032 px) undownscaled; the mask model still reads at most `MAX_MASK_DIM` (2048). | 2048 (half of a 12 MP photo's long edge); 6144/8192 (warp and memory grow for photos nobody takes); leaving the constant in `routes.py` (importing `routes` in a test loads the tracer models and the ORT provider). | `test_a_phone_photo_keeps_its_own_resolution_on_the_way_in` (4032 px, ratio 1.0, bytes identical), `test_the_stored_long_edge_is_at_least_4096_pixels`. |
| D4 | **Choose another photo** lives in the trace page's sidebar above the step card (all steps); its hidden input carries `data-testid="replace-photo-input"`. On success it `router.push`es `/trace/<new id>` with the station and `loop=1` carried over. With outlines on the session a ConfirmModal asks first (`Replace photo` / `Keep this photo`). | A modal-only flow on the home page (the home page navigates away on pick; the gripe is inside a session); reusing the session (its outlines belong to the old photo); a plain browser `confirm()` (the app has ConfirmModal). | `page.test.tsx` `trace editor choose another photo` (4): fresh session + push, station/loop carried, asks first and cancel keeps, confirm then upload. |

## Evidence

- Red proof: 4 new `page.test.tsx` tests fail on the pre-change page (button not found); the
  backend test file cannot even import `MAX_UPLOAD_DIM` from `app.constants` and the probe
  prints the old numbers (sampling 2, q90 table `[3,2,2,3]`, 4032 → 2048 ratio 0.508, corrected
  path `_corrected.jpg`).
- Green: backend 6 passed; frontend 79 files / 701 passed; `tsc --noEmit` rc=0.

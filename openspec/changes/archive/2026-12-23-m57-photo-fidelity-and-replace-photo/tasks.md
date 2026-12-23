# Tasks — m57-photo-fidelity-and-replace-photo

- [x] 1.1 Spec delta: photo fidelity on the way in; choose another photo from a session.
- [x] 1.2 Backend tests `tests/test_tracefinity_photo_fidelity.py` (7) + red probe.
- [x] 1.3 Frontend tests: `page.test.tsx` `trace editor choose another photo` (4), `api.test.ts` untouched-file case (+1).
- [x] 2.1 `image_ingest.py` quality/subsampling constants; `image_processor.py` PNG corrected photo; `constants.py` `MAX_UPLOAD_DIM = 4096`.
- [x] 2.2 `app/trace/[id]/page.tsx`: the button, hidden input, handler, ConfirmModal.
- [x] 2.3 New patch `tracefinity-photo-fidelity.patch`, last in the chain; `src/lib/api.test.ts` added to the vitest list; new check `unit-tracefinity-photo-fidelity`.
- [x] 2.4 docs section, `MILESTONES.md` M57, `DECISIONS.md` row.
- [x] 2.5 Gate green, archived, deployed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red proof (backend) | probe against the old tree | sampling 2 (4:2:0), q90 table `[3,2,2,3]`, 4032×3024 → 2048×1536 ratio 0.508, corrected `_corrected.jpg` |
| Red proof (frontend) | `pnpm exec vitest run 'src/app/trace/[id]/page.test.tsx' src/lib/api.test.ts` on the pre-change page | 4 failed (Unable to find button "Choose another photo"), 31 passed |
| Backend unit | `pytest -q tests/test_tracefinity_photo_fidelity.py` against `/tmp/tf-work/backend` | 6 passed |
| Frontend unit (targeted) | `pnpm exec vitest run 'src/app/trace/[id]/page.test.tsx' src/lib/api.test.ts` | 2 files / 35 passed |
| Full frontend suite | `pnpm exec vitest run` in the scratch tree | 79 files / 701 passed |
| Typecheck | `pnpm exec tsc --noEmit` | rc=0 |
| Patch chain | 40 patches applied in order to upstream 0.12.0, then `diff -rq` vs `/tmp/tf-work` | all patches ok; no diff |
| Gate | `nix flake check --keep-going -L` | `all checks passed!`; e2e all scenarios passed; openspec validate 10 passed, 0 failed |
| Backend unit (nix) | `unit-tracefinity-photo-fidelity` | 6 passed in 0.51s |
| Frontend unit (nix) | `unit-tracefinity-frontend` | 51 files / 394 passed (was 50/386) |
| Live (phoenix) | `nix flake update sporvaerk` to `f433804`, `sudo nixos-rebuild switch --flake .#workstation` (phoenix `fec45e5`), `systemctl is-active sporvaerk-tracefinity` | active; `/health` ok; system `7c4hd9fl6d6abpapm5aa40ahvip8v3jr-nixos-system-workstation-26.11.20261020.5adc508` |
| Live bundle | served `_next/static/chunks/2sp6fvgh38zsq.js` (200, 39,551 B, md5 8fb6d9a6a5693c89424ca640bd497981) | byte-identical to the store build; carries `Choose another photo` (×2), `replace-photo-input`, `Choose another photo?`, `Replace photo`, `Keep this photo`, `Could not upload the photo` |
| Live backend source | `/nix/store/cgxkbzcj437jcmwsaps42xxpxf3j9chm-tracefinity-0.12.0-src/backend` | `JPEG_REENCODE_QUALITY = 95`, `_corrected.png`, `MAX_UPLOAD_DIM = 4096` |
| Live probe (deleted after) | 4032×3024 JPEG uploaded to `/api/upload`, corners set, `DELETE /api/sessions/{id}` | `image_width 4032 × 3024` (not downscaled), `corrected_image_url` ends `_corrected.png`, session deleted, no files left |

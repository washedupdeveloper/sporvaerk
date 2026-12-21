# Design — m11-default-tracer-birefnet

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | Default tracer by ordering `TRACERS="birefnet-lite,isnet"` in the launcher: Tracefinity uses `available_tracers[0]` for a trace request without `tracer`, and the UI preselects the first listed tracer (unless the browser stores a preference in `tracefinity.trace.preferredTracer`). | Patching the backend's default (we do not fork the app); a module `tracers` option (the packaged list is a property of the package). | `tracefinity-surface` greps `TRACERS="birefnet-lite,isnet"`; `e2e-tracefinity` asserts `GET /api/api-keys` → `provider_label` `BiRefNet Lite`, `tracers[0].id` `birefnet-lite`. |
| D2 | Keep `isnet` in the list so it can still be requested explicitly (faster, lower memory). | Dropping `isnet` (loses the fast fallback and breaks the e2e's explicit `isnet` trace). | e2e still traces the fixture with `tracer: "isnet"`; the UI offers both. |

## Notes

- `provider_label` in `GET /api/api-keys` is `TRACER_LABELS[primary]` and the primary is
  `tracers[0]`, so the change is visible from the API without opening a browser.

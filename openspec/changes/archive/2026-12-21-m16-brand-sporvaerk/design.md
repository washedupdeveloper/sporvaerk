# Design — m16-brand-sporvaerk

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | Rename only the **user-visible** brand strings (HTML title, header brand, setup/login copy, unreachable notice); internal identifiers stay `tracefinity`. | Renaming localStorage keys, the bin drag MIME type and the download file names too (existing saved UI state and saved bin JSON would stop matching; and the upstream docs URL would 404); renaming the launcher binary (the unit name and docs point at it, and the user asked for the HTML). | e2e `the served HTML is branded sporvaerk`; frontend unit `AuthGate.test.tsx` (20 tests) |
| D2 | Ship the rename as its **own patch** (`patches/tracefinity-brand-sporvaerk.patch`) applied after the bin-layout patch, not folded into it. | Appending to `tracefinity-bin-layout.patch` (the name would lie; the patch already carries 23 files of bin-layout work). | `patch -p1 --dry-run` on the upstream+stadium source: bin-layout rc=0 then brand rc=0; `tracefinity-surface` PASS |
| D3 | The copy uses the lowercase wordmark `sporvaerk` exactly as the user writes it, everywhere. | Capitalising it (`Sporvaerk`) in headings (inconsistent with `sporvaerk` used elsewhere). | e2e substring checks on the served HTML |
| D4 | Proof is the **served HTML** plus the existing `AuthGate` unit test, not a new frontend test file. | A new jsdom test rendering `layout.tsx` (it needs QueryClient, next/navigation and the whole provider tree for a string assertion). | e2e checks; `unit-tracefinity-frontend` 14 files / 103 tests |

## Notes

- The backend `FastAPI(title="Tracefinity API")` is not touched: `docs_url`, `redoc_url` and
  `openapi_url` are all `None`, so no HTML anywhere shows it.
- The TOTP issuer string is not part of the HTML and stays as it is (changing it would relabel
  existing authenticator entries).

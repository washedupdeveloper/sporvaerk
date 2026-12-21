# Design — m10-tracefinity-open-auth

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | `authMode` option with default `open`; module sets `AUTH_MODE`; the launcher defaults to `native` only when the env is unset (`export AUTH_MODE="${AUTH_MODE:-native}"`). | Changing Tracefinity's own default anywhere (we do not patch settings); keeping native and scripting a setup call with a fake email (a login nobody wants). | `unit-nixos-module`: unit text has `AUTH_MODE=open` by default, `AUTH_MODE=native` with the option. |
| D2 | Existing state dir: delete `storage/users.json` and `storage/auth_tokens.json` once, then switch. | `AUTH_ALLOW_ACCOUNT_DATA_WITHOUT_LOGIN=true` with the account left on disk (the dangerous option the app warns about). | After removal + switch: `/api/auth/status` mode open; `GET /api/tools` 200 without cookie; the two Bahco tools still listed. |

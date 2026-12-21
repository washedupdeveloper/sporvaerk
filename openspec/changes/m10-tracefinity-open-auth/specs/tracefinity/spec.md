## ADDED Requirements

### Requirement: The local service runs without a login by default

`services.sporvaerk.tracefinity.authMode` MUST exist with type `open` | `native`, defaulting
to `open`. The rendered unit MUST carry `AUTH_MODE=<authMode>`, the launcher MUST use the
environment's `AUTH_MODE` when set (defaulting to `native` when run standalone), and with
`open` the UI and the API MUST serve the state with no account and no redirect to login.

#### Scenario: The rendered unit defaults to open auth

- **WHEN** a NixOS configuration enables `services.sporvaerk.tracefinity` without setting
  `authMode`
- **THEN** the unit text contains `AUTH_MODE=open`

#### Scenario: Native auth is still one option away

- **WHEN** `services.sporvaerk.tracefinity.authMode = "native"`
- **THEN** the unit text contains `AUTH_MODE=native`

#### Scenario: A fresh open-mode install needs no account

- **WHEN** the service runs with `AUTH_MODE=open` on a state directory with no `users.json`
- **THEN** `GET /api/auth/status` answers `mode: "open"`, `setup_required: false`, and
  `GET /api/tools` answers 200 without a cookie

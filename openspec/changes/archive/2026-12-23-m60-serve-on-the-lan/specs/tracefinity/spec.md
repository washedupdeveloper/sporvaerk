# Tracefinity spec delta — m60

## ADDED Requirements

### Requirement: The launcher binds an IPv4 host, loopback by default

The launcher MUST accept `--host ADDR` (an IPv4 literal, default `127.0.0.1`) and write
`listen ADDR:PORT` into nginx; uvicorn and the Next server MUST stay on loopback; a value that
is not an IPv4 literal MUST be refused with exit 2.

#### Scenario: The default config is loopback-only

- **WHEN** the launcher starts without `--host`
- **THEN** `nginx.conf` holds `listen 127.0.0.1:PORT;` and the serving line names `127.0.0.1`

#### Scenario: --host 0.0.0.0 faces the network

- **WHEN** the launcher starts with `--host 0.0.0.0`
- **THEN** `nginx.conf` has `listen 0.0.0.0:PORT;`, the serving line names `0.0.0.0`, and
  `/health` still answers on `127.0.0.1`

#### Scenario: Garbage is refused

- **WHEN** `--host` is `localhost`, `127.0.0`, `127.0.0.256`, `0.0.0.0;id` or `0.0.0.0:80`
- **THEN** the launcher exits 2 and says the value must be an IPv4 address

### Requirement: Serving beyond loopback needs a login and a closed setup

The NixOS module MUST refuse (eval-time assertion) `host != 127.0.0.1` while `authMode` is
`open`, and while `authSetupEnabled` is true; `ExecStart` MUST pass `--host`, and
`AUTH_SETUP_ENABLED` MUST be set from `authSetupEnabled`. The default (`127.0.0.1`, open auth)
MUST not be refused.

#### Scenario: 0.0.0.0 under open auth is refused

- **WHEN** `services.sporvaerk.tracefinity = { enable = true; host = "0.0.0.0"; }`
- **THEN** the module's assertions fail and name `AUTH_MODE`

#### Scenario: 0.0.0.0 with setup still open is refused

- **WHEN** `host = "0.0.0.0"`, `authMode = "native"`, `authSetupEnabled` left true
- **THEN** one assertion fails and names `authSetupEnabled`

#### Scenario: 0.0.0.0 with auth native and setup closed is allowed

- **WHEN** `host = "0.0.0.0"`, `authMode = "native"`, `authSetupEnabled = false`
- **THEN** the unit has `--host 0.0.0.0`, `AUTH_MODE=native`, `AUTH_SETUP_ENABLED=false` and no
  assertion fails

## ADDED Requirements

### Requirement: The web UI is branded sporvaerk

The packaged frontend MUST present the program as **sporvaerk** rather than Tracefinity: the HTML `<title>`, the header brand, the setup and login copy, and the unreachable-server notice MUST read sporvaerk. Internal names (storage keys, the bin drag MIME type, download file names and the upstream docs URL) stay unchanged.

#### Scenario: The served HTML is branded sporvaerk

- **WHEN** the launcher serves `/setup` before first-run setup
- **THEN** the HTML title reads `sporvaerk`, the header brand reads `sporvaerk`, the page says `Welcome to sporvaerk`, and the HTML contains no `Tracefinity`

#### Scenario: The login copy is branded sporvaerk

- **WHEN** `GET /login` is served
- **THEN** the page says `Sign in to your sporvaerk account.` and contains no `Tracefinity`

#### Scenario: The unreachable-server notice names sporvaerk

- **WHEN** the auth status request fails with HTTP 502
- **THEN** the notice reads `Can't reach the sporvaerk server (HTTP 502).` and offers the restart advice

#### Scenario: The brand rename is in the built bundle

- **WHEN** the built frontend is inspected
- **THEN** its bundle contains `Welcome to sporvaerk` and no `Tracefinity`

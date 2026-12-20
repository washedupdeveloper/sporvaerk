## ADDED Requirements

### Requirement: The flake exposes a NixOS module that runs Tracefinity as a service

The flake SHALL expose `nixosModules.tracefinity`; with `services.sporvaerk.tracefinity.enable`
the NixOS unit `sporvaerk-tracefinity` MUST run the launcher with `--data-dir
/var/lib/tracefinity --port <port>` (default 3000), `StateDirectory=tracefinity`,
`After=network.target`, `DynamicUser=true`, and an `ExecStartPost` that waits for `GET /health`
to answer 200 before the unit counts as started.

#### Scenario: The rendered unit carries the service contract

- **WHEN** a NixOS configuration enabling `services.sporvaerk.tracefinity` is evaluated
- **THEN** the `sporvaerk-tracefinity.service` text has `StateDirectory=tracefinity`, `After`
  including `network.target`, `DynamicUser=true`, `WantedBy=multi-user.target`, `ExecStart`
  running `tracefinity --data-dir /var/lib/tracefinity --port 3000`, and an `ExecStartPost`
  whose script polls `http://127.0.0.1:3000/health`

#### Scenario: The service is off unless enabled

- **WHEN** a NixOS configuration imports the module without setting `enable`
- **THEN** no `sporvaerk-tracefinity` service exists

#### Scenario: The port option reaches the launcher and the probe

- **WHEN** `services.sporvaerk.tracefinity.port = 3100`
- **THEN** `ExecStart` passes `--port 3100` and the `ExecStartPost` script polls
  `http://127.0.0.1:3100/health`

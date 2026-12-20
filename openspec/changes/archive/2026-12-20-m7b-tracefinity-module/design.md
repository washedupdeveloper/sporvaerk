# Design — m7b-tracefinity-module

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| D1 | The module is exported by sporvaerk (`nixosModules.tracefinity`); the launcher comes from this flake's `packages.<system>.tracefinity`, so the module carries no pin. | Phoenix defines its own unit (two homes for one unit; phoenix would carry launcher paths). | `nixosModules.tracefinity` evaluates; `unit-nixos-module` passes. |
| D2 | Readiness is `ExecStartPost` polling `http://127.0.0.1:<port>/health` until 200 (120 s), `Type=exec`. | Plain `Type=simple` (start returns before uvicorn imports the weights); an sd_notify wrapper (a new process to maintain; the launcher speaks no sd_notify). | Rendered unit has `ExecStartPost=`; its script contains `/health`; `unit-nixos-module` passes. |
| D3 | State in `StateDirectory=tracefinity` (`/var/lib/tracefinity`), `DynamicUser=yes`; the launcher seeds the pinned models there on start. | A static `tracefinity` system user; reusing `nix run`'s `~/.local/share/sporvaerk` default for a system unit (writing into a home). | `systemctl is-active sporvaerk-tracefinity` -> `active`; `ls /var/lib/tracefinity/.u2net/models` shows the weights. |
| D4 | Option namespace `services.sporvaerk.tracefinity.*`; unit `sporvaerk-tracefinity`. | `services.tracefinity` (squats a generic name another module may want). | Acceptance name from MILESTONES M7b; unit is active. |

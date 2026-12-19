# tracefinity Specification

## Purpose

Run Tracefinity (photos of tools to traced outlines and Gridfinity bins) from this flake on
127.0.0.1 in the WSL2 NixOS guest, with its state in one data directory and its model weights
pinned, so the tracing pipeline works offline and feeds the later storage artifacts.

## Requirements

### Requirement: The flake exposes Tracefinity as a package and a launcher app

The flake SHALL provide `packages.tracefinity` and `apps.tracefinity`, where the app starts
the Tracefinity web UI and API in the foreground against a state directory, and `--help`
prints usage and exits successfully without starting any process.

#### Scenario: Help is side-effect free

- **WHEN** a user runs `nix run .#tracefinity -- --help`
- **THEN** usage is printed, the exit status is 0, and no uvicorn, nginx or node process
  started by the launcher is running

#### Scenario: Fresh state dir serves the UI and API

- **WHEN** the launcher is started on a fresh state directory and an unused port
- **THEN** the API answers `GET /health` with `200` and the auth status reports
  `setup_required: true`, and the UI page returns an HTML document, all on `127.0.0.1`

### Requirement: All persistent state lives under one data directory

The launcher MUST confine every file Tracefinity writes to the data directory it is given:
processed-photo storage, rembg weights, the numba cache and `HOME`-relative files.

#### Scenario: State layout after a first boot

- **WHEN** the launcher runs against an empty directory
- **THEN** the files created are only `storage/`, `.u2net/`, `numba/` and `home/` at its top
  level, and `storage/` holds the Tracefinity JSON store and its per-account directories

### Requirement: The app boots and traces without network access

Once the model derivations are built, the launcher MUST start and the local tracer MUST run
with no network, using weights seeded from the pinned derivations.

#### Scenario: Offline boot with seeded weights

- **WHEN** the launcher runs with networking unavailable
- **THEN** the backend starts and `GET /health` answers `200`

#### Scenario: Seeded weights are the pinned files

- **WHEN** the launcher has seeded the model directory
- **THEN** `u2netp.onnx`, `isnet-general-use.onnx` and `birefnet-general-lite.onnx` are present
  under `$DATA/.u2net/models/` and each file's SHA-256 equals the hash pinned in the flake

### Requirement: A photo is traced into a saved tool and a printable bin

With a calibrated photo uploaded and corners set, the local `isnet` tracer SHOULD produce at
least one closed polygon, saving it MUST add a tool to the library, and generating a bin
from that tool MUST produce a non-empty, watertight STL.

#### Scenario: Trace, save and generate

- **WHEN** the fixture photo is uploaded, corners are set for A4, a trace is requested with
  the `isnet` tracer, the polygons are saved as tools and a bin is created and generated
- **THEN** the trace returns at least one polygon with three or more points, the saved tool
  appears in `GET /api/tools`, and the generated STL is non-empty and watertight

### Requirement: Stopping the launcher leaves no process behind

When the launcher exits, whether because it was signalled or because one of its processes
failed, it MUST terminate every process it started.

#### Scenario: No children survive the launcher

- **WHEN** the launcher is sent SIGTERM and then has exited
- **THEN** no uvicorn, nginx or Next `server.js` process from that run remains

### Requirement: Only packaged tracers are offered

The launcher MUST configure Tracefinity with the tracer set it packages (`isnet`,
`birefnet-lite`), and a trace request for a tracer outside that set MUST be refused.

#### Scenario: Unpackaged tracer is refused

- **WHEN** a trace is requested with `tracer: "inspyrenet"`
- **THEN** the API answers `400` and says the tracer is not available

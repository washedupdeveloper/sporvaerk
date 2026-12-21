## MODIFIED Requirements

### Requirement: Only packaged tracers are offered

The launcher MUST offer the tracers it packages with `birefnet-lite` first — the most capable
local model for CPU — and `isnet` second, so the default (primary) tracer, used when a trace
request names none and preselected by the UI, is `birefnet-lite`. A request naming a tracer
outside that set MUST be refused.

#### Scenario: The default tracer is BiRefNet Lite

- **WHEN** `GET /api/api-keys` is called on the running launcher
- **THEN** `provider_label` is `BiRefNet Lite` and `tracers[0].id` is `birefnet-lite`

#### Scenario: Unpackaged tracer is refused

- **WHEN** a trace is requested with `tracer: "inspyrenet"`
- **THEN** the API answers `400` and says the tracer is not available

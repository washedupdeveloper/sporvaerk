## ADDED Requirements

### Requirement: A keyed benchmark endpoint runs through the loopback auth proxy

`scripts/auth-proxy.py` MUST forward OpenAI-compatible requests on loopback to an upstream,
injecting `Authorization: Bearer <key>` read from an environment variable or a dotenv file,
streaming the response, binding loopback only, and never writing the key to its output.

#### Scenario: The bearer header is injected and a client-sent one is replaced

- **WHEN** a POST to `/v1/chat/completions` arrives at the proxy with a wrong `Authorization`
  header and the proxy was started with key `K`
- **THEN** the upstream receives `Authorization: Bearer K`, the same path (no doubled `/v1`)
  and a byte-identical body

#### Scenario: An SSE response streams back intact

- **WHEN** the upstream answers an event stream in chunks
- **THEN** the client receives the events in order

#### Scenario: The key can come from a dotenv file and is never logged

- **WHEN** the key variable is absent from the environment and present in `--env-file`
- **THEN** the proxy uses it; with no key anywhere it exits non-zero; the key string does not
  appear in the proxy's stderr

### Requirement: The v1 assistant benchmark runs on the pinned release

The documented procedure (desktop app started with `--control <PORT>`, `bench-assistant` from
the matching `solidcraft-cli` against the proxy, `--timeout-s`) MUST pass the eleven v1 tasks
on SolidCraft 0.68.0 for `deepseek-v4.1-flash-1017`, and the documentation MUST record what a
key's minimum-discount floor does to another model's run.

#### Scenario: 1017 scores 11/11 on 0.68.0

- **WHEN** `bench-assistant` runs the v1 test with `deepseek-v4.1-flash-1017` against the
  0.68.0 app through the proxy
- **THEN** the summary is `11/11 passed` and the task times total about 304 s

#### Scenario: A discount-floor refusal is not reported as a model failure

- **WHEN** the key's minimum-discount floor excludes `deepseek-v4.1-flash-1214`
- **THEN** every task fails in 1–2 s with `HTTP 503 minimum_discount_supply_cooldown`, the
  result is recorded as a key-floor refusal (not a model score), and the docs say to lower the
  key's floor at or below the model's best live offer to measure it

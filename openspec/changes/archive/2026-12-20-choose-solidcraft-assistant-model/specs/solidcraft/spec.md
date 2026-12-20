## ADDED Requirements

### Requirement: The SolidCraft assistant model is recorded and smoke-tested

The repository MUST record which model drives SolidCraft's assistant and which orchestrates
it, the Surplus endpoint and model ids they use, and the evidence for the choice, and the
assistant model MUST answer a request with a native tool call through Surplus.

#### Scenario: The two roles are documented

- **WHEN** `docs/usage-solidcraft.md` is read
- **THEN** it names `deepseek-v4.1-flash-1214` as the orchestrator (Hermes, MCP client) and
  `deepseek-v4.1-flash-1017` as the SolidCraft assistant, with the endpoint
  `https://api.surplusintelligence.ai/v1` and the model ids

#### Scenario: The decision row carries the evidence

- **WHEN** `DECISIONS.md` is read
- **THEN** O8 is resolved with the CAD bench result (11/11 v1, 12/12 v2), the dated Surplus
  realised price and the key smoke-test result, and no bench-assistant comparison is claimed

#### Scenario: The assistant model answers with a native tool call

- **WHEN** a chat completion is sent to Surplus for `deepseek-v4.1-flash-1017` with a tool
  definition and `tool_choice: auto`
- **THEN** the response has `finish_reason: tool_calls` with the tool's arguments

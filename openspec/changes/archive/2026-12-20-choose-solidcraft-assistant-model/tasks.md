# Tasks — choose-solidcraft-assistant-model

- [x] 1.1 Smoke-test both models with the configured Surplus key (1-token probe; native tool call on 1017).
  prove: `POST https://api.surplusintelligence.ai/v1/chat/completions` (probe in the change record).
- [x] 1.2 Record the choice: `DECISIONS.md` O8 resolved, `MILESTONES.md` M5 done, `docs/usage-solidcraft.md` "Assistant model".
  prove: `grep -n "Resolved — \`deepseek-v4.1-flash-1017\`" DECISIONS.md`.
- [x] 1.3 Spec delta for the solidcraft capability; change archived.
  prove: `nix run .#openspec -- validate --all --strict` and `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| 1017 and 1214 are buyable with the key | 1-token chat completion against Surplus | `200` on both (`finish: length`, 16 reasoning tokens, 1 µ$ / 2 µ$) |
| 1017 calls tools natively | chat completion with an `echo` tool, `max_tokens 600` | `finish_reason: tool_calls`; arguments `{"text": "hi"}`; 22 µ$; 304 prompt / 69 completion tokens |
| The price basis is dated and recorded | Surplus market pages parsed (best live / realised / 24h) | 1017: $0.0345 / $0.161 realised (77% off), best live $0.0075 / $0.035, 7,108,917 req/24h |
| Docs and decision rows agree | `grep` on DECISIONS.md / MILESTONES.md / docs/usage-solidcraft.md | O8 resolved text, M5 status done, assistant-model section present |

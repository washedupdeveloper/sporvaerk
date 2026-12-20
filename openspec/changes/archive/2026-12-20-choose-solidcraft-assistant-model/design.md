# Design — choose-solidcraft-assistant-model

## Decisions

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| D1 | Keep DeepSeek flash as the model pair: `deepseek-v4.1-flash-1214` orchestrates (Hermes, MCP client of `solidcraft-cli mcp --headless`) and `deepseek-v4.1-flash-1017` runs SolidCraft's assistant. | One bigger model doing both; a second provider. | Smoke through the configured Surplus key (2026-12-20): `POST /v1/chat/completions` 1-token probe → `200` for both 1017 and 1214 (cost 1 µ$ and 2 µ$; `finish: length`, all 16 completion tokens reasoning — the small-cap trap). Tool probe on 1017 (`tools` with an `echo` function, `max_tokens 600`) → `finish_reason: tool_calls`, one `tool_calls` entry with `arguments {"text": "hi"}`, 22 µ$ — SolidCraft requires native tool calling. |
| D2 | 1017, not 1214, for the CAD side: 1017 is the snapshot the CAD bench measured. | 1214 (newer, untested on the bench, realised $0.0522/$0.209 vs 1017's $0.0345/$0.161 — 1.5× dearer). | SolidCraft #4851: `deepseek-v4.1-flash-1017` 11/11 v1 and 12/12 v2 on 0.58.0 and 0.60.1 (0.60.1: 588 s, $0.563); Surplus book 2026-12-20: 7-day realised 77% off → $0.0345 / $0.161 per M, best live $0.0075 / $0.035 (95% off), 7.1M requests/24h, 84 sellers. |
| D3 | Buy nothing more: GLM 5.4, qwen4-max, Claude and GPT-6 Astra were priced and declined. | qwen4-max (the other 12/12: realised $0.42/$1.27 → ~8× the cost per v2-style run); GLM 5.4 ($0.19/$0.61, 3.7×, no CAD trial); Claude Sonnet 5.5 / Opus 5.5 / GPT-6.3 Astra (19–36× per run at realised prices, no CAD trial). | Owner's instruction: "If I am happy with the 1017 I see no reason in spending more money." Price table in the session record (parsed from the Surplus market pages). |
| D4 | No `bench-assistant` run. | Running the 12-task bench on 0.68.0 first (needs the Windows SolidCraft app open with its control channel and a `--connect`). | The bench was already run upstream on the same model snapshots; the smoke test proves the key, the endpoint and the tool-call shape on the pinned CLI's era. Recorded as not run in `docs/usage-solidcraft.md`. |

## Measurements (2026-12-20)

- Surplus catalog `/v1/models` is public (594 ids) and its market pages now say `Best price now`
  where `model-routing`'s parser expects `Benchmark price · …` (the skill's `refresh` fails;
  pages parsed directly for this decision).
- `deepseek-v4.1-flash-1017` realised $0.0345 / $0.161 per M, best live $0.0075 / $0.035,
  7,108,917 requests/24h; `deepseek-v4.1-flash-1214` realised $0.0522 / $0.2088, best live
  $0.012 / $0.048, 5,765,403 requests/24h.
- Tool probe on 1017: `finish_reason: tool_calls`; usage 304 prompt / 69 completion (31
  reasoning); cost 22 µ$.

# Design — m6-tracefinity-local-wiring

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| D1 | A wrapper app (`tracefinity-local`) sets the four naming variables with `:-` defaults and execs the launcher, instead of baking them into the launcher or requiring manual exports. | Changing the launcher's defaults (would force local naming even when no server runs: naming failures are non-fatal but every trace would wait on a connect timeout); a separate `TOOL_LABEL_*` doc-only recipe (already existed; users still type four exports). | `checks.tracefinity-local-surface`: `--print-naming-env` shows the four defaults and an overridden `TOOL_LABEL_PROVIDER`/`OPENROUTER_URL`. |
| D2 | `--print-naming-env` escape hatch in the wrapper so the defaults are testable without booting three services. | Inspecting the generated script text (brittle, shellcheck output varies). | Sandbox check greps the printed lines. |
| D3 | LLM files live in `C:\Users\Storm\llm cpp tracefinity\` on the Windows host (owner's folder name), with `start-llama-server.cmd` using `%~dp0` so the folder can be renamed/moved. | Keeping them in Hermes scratch (pruned 24 h idle); storing under WSL (9P loads for the Windows server + VHDX growth). | Moved with PowerShell; `sha256sum` on the moved `models/*.gguf` and the two zips matches the recorded hashes; `/v1/models` from WSL 200 after restarting from the new path; `tracefinity-local` live trace → `t-shaped tool`. |

## Notes

- The owner's folder on disk is `llm cpp tracefinity` (the message said `cppp`); the empty
  `llm cpp tracefinity` folder that existed was used as the destination and `C:\Users\Storm\llm`
  removed once emptied.
- ROCm zip hash recorded: `e108955e6c8678db03d442a14c60b398535db12f2479ca22ad068ce1f553a600`.

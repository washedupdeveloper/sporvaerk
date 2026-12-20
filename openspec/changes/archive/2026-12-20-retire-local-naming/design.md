# Design — retire-local-naming

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| D1 | Remove `tracefinity-local` and keep `TOOL_LABEL_PROVIDER=none`: names are typed in the Tool editor or produced by Hermes from the photo. | Keeping the wrapper as "opt-in" (still implies a server for labels; the owner's objection was the setup existing for naming at all). | `nix/tracefinity.nix` equals the pre-wrapper version (`git show 6d88d6b^:nix/tracefinity.nix`); gate green with the check gone. |
| D2 | Keep `packages.llm-check` and `docs/usage-llm.md` as an unused, measured spare rather than deleting the M6 record. | Removing all M6 artifacts (loses measured Vulkan-vs-CPU-vs-ROCm numbers and the `llm-check` probe that costs nothing). | `llm-check-offline` still passes; docs carry the "not used by the pipeline" status block. |
| D3 | Stop `llama-server.exe`; leave the 5.5 GB of files at `C:\Users\Storm\llm cpp tracefinity\` for the owner to delete. | Deleting them unasked (owner may want the endpoint as a spare); leaving the server running (nothing consumes it). | `Get-Process llama-server` → 0; `curl :8090` fails. |

## Notes

- Tracefinity's bundled models (`isnet-general-use`, `birefnet-general-lite`, `u2netp`) are
  segmentation nets: they output masks, not names. That is why naming never came "for free".

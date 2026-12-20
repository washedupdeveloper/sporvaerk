# Record the SHA-256 of the M6 artifacts

## Why

The M6 measurements were taken with four downloaded artifacts (two llama.cpp b13547 Windows
zips, the Qwen3-VL-4B Q4_K_M GGUF and its mmproj). The doc names them but not their hashes,
so a later download cannot be checked against what was measured.

## What Changes

- `docs/usage-llm.md`: a table of the four recorded SHA-256 values (computed by
  `sha256sum` after the download: `da9f7287…` vulkan zip, `73295630…` cpu zip, `66358cb1…`
  Q4_K_M GGUF, `30ba2c7d…` mmproj Q8_0).

## Out of scope

- Pinning the artifacts in Nix (the server is the Windows binary, Route B; a fixed-output
  derivation is only needed once a gate consumes them).

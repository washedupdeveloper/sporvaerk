# Design — m45-channel-regenerate

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | `channels` is added to `generationKey` **and** to the 1 s regenerate effect's deps — the key is what the dedupe compares, the deps are what schedules the timer. | Adding it only to the deps (the timer fires, `doGenerate` compares `generationKey` against `lastGenerateRef` and returns — no rebuild); adding it only to the key (the key changes but no effect schedules the timer). | `page.channels.test.tsx`: with only the deps change the add test still fails; with both it passes and `generateBinStl` is called. |
| D2 | The three tests live in their own page test file (`page.channels.test.tsx`), not in `page.test.tsx`, and the drag test stubs `requestAnimationFrame` synchronously + mocks `getBoundingClientRect` after render. | Extending `page.test.tsx` (the existing file's `beforeEach` resets the mocks and four tests there already fight over `generateBinStl` calls); a plain `fireEvent.click` on a channel (that is the m44 bug — the selection is cleared by the trailing click, so the drag never starts). | First run: the drag test failed on the real code until the rAF stub and the rect mock were added; both added, all three pass. |

## Evidence

- `nix shell nixpkgs#nodejs_24 nixpkgs#pnpm_10 -c pnpm exec vitest run` (scratch tree):
  68 files / 592 tests passed (was 67 / 587).
- Red proof: the 3 channel tests fail on the unpatched `page.tsx`.
- Patch chain: 28 patches applied in order to upstream 0.12.0, `diff -rq` vs `/tmp/tf-work`
  clean.

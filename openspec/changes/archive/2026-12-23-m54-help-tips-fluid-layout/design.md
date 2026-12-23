# Design — m54-help-tips-fluid-layout

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | One shared `HelpTip` (button + `role="tooltip"`, shown on `group-hover/help` and `group-focus-within/help`); the bin configurator keeps its call sites unchanged apart from the props. | Keeping the private span in BinConfigurator and copying it into the pages (three copies of the same tooltip CSS). | `HelpTip.test.tsx`: the button is named "About <label>", the tooltip carries the text and both reveal classes. |
| D2 | Explainers added where a number or label needs context (Dimensions rows, 3D preview header, flow strip). The Padding row's raw `title` becomes a "?". | Tooltips on every toolbar icon (the toolbars already have `title` hints). | `bins/[id]/page.test.tsx`: "About Width/Depth/Height/Padding/the 3D preview" and "About Clearance" exist, the Height tooltip explains the 7 mm unit. |
| D3 | Widths come from three CSS variables in `globals.css`; the page sets the columns, the editor reads the same variables for its toolbar band (`calc(var(--tool-left-col,280px)+50px)`), so the two cannot drift. Fallbacks keep a standalone editor sane. | Duplicating the clamp in both files; measuring with a ResizeObserver. | `tools/[id]/page.test.tsx` asserts `w-[var(--tool-left-col)]` / `w-[var(--tool-right-col)]`; `ToolEditor.shortcuts.test.tsx` asserts both band classes. |
| D4 | The toggle becomes a real switch (`role="switch"`, `aria-checked`, `aria-label`), which also gives the row's only `switch` role for tests. | Leaving it role-less and selecting the "?" out of the row in tests (fragile). | `BinConfigurator.depth.test.tsx` (4 tests) passes with `getByRole('switch')`. |

## Evidence

- `pnpm exec vitest run` (scratch tree): 77 files / 682 tests passed (was 76 / 676).
- Red proof: 7 tests fail on the reverted sources (HelpTip missing, no "?", fixed widths).
- `npx tsc --noEmit`: rc=0.
- Patch chain: 37 patches applied in order to upstream 0.12.0, `diff -rq` vs `/tmp/tf-work` clean.

# Design — m50-panel-column

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The page owns two flex columns (`editor-left-column`, `editor-right-column`); cards stack in flow inside them, so a taller card pushes the next down instead of a fixed top offset colliding with it. | Keeping absolute offsets and bumping `top-[70px]` to a larger constant (breaks again the moment the Side profile card wraps its button label). | `page.test.tsx`: both columns are `flex-col` and hold their cards. |
| D2 | The editor's cutout parameter panel is **portaled** into a slot inside the right column when the page provides a host element (`rightPanelHost`), so the panel stays the editor's state (`selectedHole`, `editHole`) but sits in the page's column; without a host it falls back to its anchored absolute position. | Lifting the cutout selection out of the editor into the page (a wide prop surface for one panel); moving the panel into the page and duplicating the param state (two sources of truth). | `page.test.tsx` "ports the selected cutout parameter panel into the right column"; the existing `ToolEditor.test.tsx` inspector tests (no host) still pass. |
| D3 | The toolbar band reserves the right column the same way it already reserved the left (`right-[268px]` = 240 wide + margin + gap, beside the existing `left-[330px]`). | Letting the toolbar overlap the cards (the bug); auto-measuring the columns with a ResizeObserver (more moving parts for a static layout). | Toolbar band's right inset exceeds the column width + margins; on narrow widths the toolbar wraps within the band (`max-w-full`, `flex-wrap` in the toolbar). |

## Evidence

- `pnpm exec vitest run` (scratch tree): 73 files / 647 tests passed (was 73 / 645).
- Red proof: the two new `page.test.tsx` tests fail on the unpatched page/editor; the two
  pre-existing page tests pass.
- `npx tsc --noEmit`: rc=0.
- Patch chain: 33 patches applied in order to upstream 0.12.0, `diff -rq` vs `/tmp/tf-work` clean.

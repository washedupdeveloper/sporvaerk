# Design — m53-bin-sidebar-flow

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | One `sidebarOpen` state plus `localStorage` read in a mount effect and written in the toggle; collapsed renders only the toggle rail header (`data-state`), expanded renders the scroll area and the export footer in a fragment. | Reading localStorage in the initialiser (hydration mismatch risk); a CSS-only `:has` toggle (not testable through state). | `page.test.tsx`: collapse → `data-state=collapsed`, `Dimensions` gone, `w-9`, storage `collapsed`; second render starts collapsed. |
| D2 | `nextAction` is a pure exported function of the strip's own props and is rendered after the step list as `Next: …`. | Duplicating the step logic in a `useNextStep` hook in the page (two sources of truth for "what is next"). | `FlowStrip.test.tsx`: exact hint text for empty / placed / ready. |
| D3 | Narrow screens stack canvas and preview (`flex-col lg:flex-row`); heights use `100dvh`. | Hiding the 3D pane on narrow screens (the preview is the point). | `page.test.tsx`: the `bin-editor` parent carries `flex-col` and `lg:flex-row`. |

## Evidence

- `pnpm exec vitest run` (scratch tree): 76 files / 676 tests passed (was 75 / 670).
- Red proof: 6 new tests fail on the reverted `FlowStrip.tsx` and `bins/[id]/page.tsx`.
- `npx tsc --noEmit`: rc=0.
- Patch chain: 36 patches applied in order to upstream 0.12.0, `diff -rq` vs `/tmp/tf-work` clean.

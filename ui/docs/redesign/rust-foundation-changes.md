# New on `rust-foundation`, compared with `fixes-port-redesign`

Notes to go with `rust-foundation-changes.csv`. Compared `rust-foundation` at `7e594bf` with
`fixes-port-redesign` at `e5ef56b` (both on washedupdeveloper, 2026-12-30). They split at
`243904c`; `rust-foundation` has 21 commits since (r92 to r100, plus fonts).

## Summary
- **Clean:** the chamfer fix and the fonts apply together with no conflicts.
- **Conflicts:** most screen changes, because the redesign rewrote the same bin screen.
- **Server:** merges with no conflicts.
- **Already there:** none in full. One is partly there (U002) and one is not needed (U004).

## By category

### Cutting and fit
- Top chamfer is the same width all the way round. (U005, clean)
- Tools can no longer overlap, even with a 0 mm margin. (U006 to U008)
- "Padding" is now "Tool margin". (U009)

### 2D plane
- Pockets and channels are drawn as they will be cut. (U001, U002)
- Shift constrains a drag or turn; Ctrl lines it up, with a guide line. (U011 to U014)

### Finger channels
- A channel can be pinned to a tool. (U010)

### Tool list
- Each tool shows its outline. (U003, U004)

### Groundwork
- Bold fonts for bin labels, not used yet. (U015)

## Suggested order
1. Chamfer and fonts (U005, U015).
2. Drawn pockets, then tool margin (U001, U002, U006 to U009). The margin needs the first.
3. Tool outlines and pinned channels (U003, U010).
4. Shift and Ctrl with the guide (U011 to U014).

## Conflicts in a trial merge
`BinStep.svelte` (11 places), `LayoutPlane.svelte` (2), `ToolThumb.svelte`, `drawer.ts`,
`layout.ts`, two test files, `docs/manual-testing.md` and `openspec/specs/ui/spec.md`.

## Not confirmed
- Nothing was built or tested. "Clean" means git applied it, not that it works.
- "Rework" and "conflicts" come from the trial merge and reading the code.

## Outcome
All of `7e594bf` is now merged into `fixes-port-redesign` on the EVEI2YONE fork (Phases 2 to 11).
The CSV above describes the state before that.

Where it differs from `rust-foundation`:
- No add-tool buttons (r94): the single tool list already adds tools.
- A pinned channel is not moved again after the server answers; `rust-foundation` appears to move it
  twice when the server shifts a tool (read from code, not run).
- Tool margin stays under **Advanced**, and the pin dropdown is in the shared hole and channel rows.

Not tested: the server code was not compiled and the app was not built or run. The helper unit
tests passed (337) with a stand-in runner; `viewer.test.ts` could not load.

## Bin labels (r101 to r105)
Listed in `rust-foundation-changes-r101-r105.csv`, then merged up to `4b535a3` (Phases 14 to 18).
In the redesign the labels are a drawer section, typed changes wait like other settings, and only
the primary mouse button drags or turns a label.

The three problems found while merging are fixed here (`bin-label-fixes`); `rust-foundation` still
has them: saved labels load with the bin, dragging a label no longer pans, and a label inside the
walls stands on what is under its anchor.

Not compiled, built or run. Helper unit tests passed (337); `viewer.test.ts` could not load.

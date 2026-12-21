# Undo and redo in the bin editor

## Why

The tool editor has Undo/Redo; the bin editor has none — a stray drag, a delete or a Nest
that repacked the bin could only be repaired by hand. tooltrace exposes Undo/Redo in its
designer; the bin editor has the same need and the state is already snapshots.

## What Changes

- NEW `frontend/src/hooks/useBinHistory.ts`: snapshot history (commit / beginDrag / endDrag /
  undo / redo / reset, `canUndo` / `canRedo`) capped at `MAX_HISTORY` (50). A change while a
  drag is open is deferred and recorded as one entry on release; undo/redo return the state
  to apply.
- `frontend/src/app/bins/[id]/page.tsx`: history over `{ placedTools, textLabels, config }`;
  every `onPlacedToolsChange` / `onTextLabelsChange`, Add tool, Nest and Optimise commits one
  entry; loading the bin resets it; Undo/Redo buttons beside the flow strip (disabled at the
  stack ends) and Ctrl+Z / Ctrl+Shift+Z outside text fields.
- tests: `hooks/useBinHistory.test.ts` (4 tests: undo/redo sequence, one entry per drag,
  redo branch dropped, reset).
- `patches/tracefinity-bin-undo.patch`; docs `docs/usage-tracefinity.md`, DECISIONS row,
  MILESTONES M24, spec delta.

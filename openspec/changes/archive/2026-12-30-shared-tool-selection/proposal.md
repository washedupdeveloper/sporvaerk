# Proposal — shared-tool-selection

## Why

The bin view split tool picking across two controls with conflicting meanings: clicking a row
in the drawer's **Tools** list replaced the entire board with that tool's stored bin, while
`+ <name>` chips buried in the **Board** section added tools to the current board, and
removal existed only on the 2D plane. Starting a new bin inside an already-open bin view also
took drawer space and muddied which stored bin was being edited, while a newly traced tool's
auto-built bin was not saved until a later edit landed.

## What Changes

- Unify bin tool selection into one drawer **Tools** list of outlined tools (`>= 3` points)
  with checkboxes for bin membership (tick adds + auto-fits; untick shares the plane's remove
  path) and row clicks to load if needed and switch the active tool for per-tool settings
  without replacing the board or its stored bin id.
- Remove the **Board** group's `+ <name>` chips and in-bin **New bin** button; start new bins
  from **Home** (**New bin** in the bar and selection notice, with zero or more tools checked).
- Save a traced tool's default single-tool bin immediately on handoff without leaking prior
  Home state, and identify stored bins by id only.

## Capabilities

- **Modified Capabilities**: `specs/ui/spec.md` — shared tool selection in the bin drawer,
  active-tool preservation of bin identity, immediate save on trace handoff, new bins started
  from Home, and removal of the in-bin **New bin** control.

## Impact

- Frontend and specs/docs only; no backend route, SQLite schema or geometry changes.

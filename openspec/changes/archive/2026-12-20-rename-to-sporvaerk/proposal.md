# Rename the flake to sporvaerk

## Why

The owner chose the name `sporvaerk` (Danish: spor = trace, værk = work/works) on 2026-12-20
after iterating over candidates. The old name `toolgrid` collides with ToolGrid®, a registered
tool-drawer organiser brand in the same category (toolgridsystem.com), and with 11 GitHub
repositories. The owner wants the local directory and the GitHub repository to carry the same
name.

## What Changes

- The repository is renamed `toolgrid` -> `sporvaerk`: local directory `~/projects/sporvaerk`,
  GitHub `washedupdeveloper/sporvaerk` (public, `main` pushed).
- Every in-tree reference is renamed: flake description, README/ARCHITECTURE/MILESTONES/
  DECISIONS, docs, the default data dir (`$XDG_DATA_HOME/sporvaerk`), the `~/sporvaerk-data`
  doc examples, the package and derivation names (`sporvaerk-py-src`, `sporvaerk-dev-python`,
  `sporvaerk-src`) and the launcher banner.
- The layout document schema identifier changes from `toolgrid-layout/1` to
  `sporvaerk-layout/1`: spec `drawer-layout`, `src/layout/planner.py`, the `--check` messages,
  `docs/usage-layout.md`, the tests.
- `DECISIONS.md`: D1 struck through and dated row D13 records the decision; O1 is resolved to
  `sporvaerk`. `MILESTONES.md` M7b names `github:washedupdeveloper/sporvaerk?ref=main`.
- Archived changes are renamed in text as well, so `git grep -i toolgrid` is empty.

## Out of scope

- Existing layout JSON files: none exist on this host (`~/.local/share/toolgrid` and
  `~/toolgrid-data` do not exist), so no migration path is written; a document still carrying
  the old schema id is refused by `--check`.
- The phoenix input (M7b) is not wired here.

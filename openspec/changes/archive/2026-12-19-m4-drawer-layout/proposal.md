# M4 — Drawer layout planner

## Why

M2 turns outlines into one foam sheet for a measured drawer, but it cannot say which tools
belong in Gridfinity bins, what size those bins take, or whether the foam area left under
them still fits the stock sheet. `MILESTONES.md` M4: drawer dimensions + chosen tools → a
layout of Gridfinity cells plus the remaining area as a foam panel, exported as JSON and as
the M2 sheet.

## What Changes

- `packages.layout` + `apps.layout` (`nix/layout.nix`): `--drawer WxHxD`, `--tools PATH`,
  `--select`, `--bin`, `--sheet-max`, `--foam`, `--clearance`, `--web`, `--out`,
  `--sheet-out`, `--check`, `--version`, `--help`.
- `src/layout/`: `storage.py` reads the Tracefinity library (`<data>/storage/<user>/tools.json`,
  points already mm); `planner.py` shelf-packs bins on 42 mm cells from the top-left, cuts the
  foam panel (`H − rows·42`) below them, plans its pockets with `outline2foam`, and validates
  the `sporvaerk-layout/1` document; `__main__.py` is the CLI.
- `nix/src.nix` shares the `src/` store copy between the `outline2foam` and `layout` launchers.
- `tests/test_layout.py` (12 scenarios) + `checks.unit-layout`; `docs/usage-layout.md`
  documents the CLI, the layout rules and the JSON schema.

## Out of scope

- Importing/exporting the andymai gridfinity-layout-tool JSON (AGPL, different schema).
- Splitting a drawer into several foam panels when it exceeds `--sheet-max` (refused by name).
- Non-rectangular foam around a short bin band (the panel is the full-width rectangle below the band).
- Bin STL/3MF generation: M3 `outline2bin` stays conditional; Tracefinity generates bins per tool.

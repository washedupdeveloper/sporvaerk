# Proposal — m50-panel-column

## Why

The tool editor page lays every floating card out at a fixed absolute offset: the breadcrumb
card at top-3.5 left-3.5, the Projects card at top-14 left-3.5, the Side profile card at
top-3.5 right-3.5, and the editor's own cutout parameter panel at top-70px right-3.5. The
cutout panel lands on top of the Side profile card whenever a cutout is selected, the
Projects card collides with the breadcrumb if the breadcrumb grows, and the toolbar band
(left-[330px] right-3.5) runs right under the right-hand cards. Each card can only live at
its one hard-coded spot.

## What Changes

- `frontend/src/app/tools/[id]/page.tsx`: the floating cards become two flex columns —
  `editor-left-column` (breadcrumb + Projects) and `editor-right-column` (Side profile +
  a panel slot div) — so cards stack in flow and push each other down instead of covering
  one another. The slot element is passed down as `panelHost`.
- `frontend/src/components/ToolEditor.tsx`: new optional `rightPanelHost` prop; when set,
  the selected cutout's parameter panel is portaled into that slot (plain stacked card),
  otherwise it keeps its anchored position (standalone editor, tests). The toolbar band's
  right inset reserves the right column (`right-[268px]` = 240 wide + margin + gap).
- tests: `app/tools/[id]/page.test.tsx` +2 (the two columns and what they hold; the cutout
  panel is portaled into the right column after Side profile).
- `nix/tracefinity.nix`: the tools page test joins the vitest list (it was not run by the
  gate before).

## Capabilities

- **Added**: `specs/tracefinity/spec.md` — "Floating panels on the tool editor page stack
  in columns and do not cover each other".

## Impact

- Frontend layout only; no API, schema or geometry change.
- Panels keep the same content and glass styling; widths are now the column's (280 left /
  240 right).
- `ToolEditor` without the prop behaves as before (existing inspector tests unchanged).

## Out of scope

- Draggable panels (the user chose the stacked column over movable panels).
- The bin editor page's panels (the padding banner / cutout panel sit on opposite sides and
  were not reported overlapping).

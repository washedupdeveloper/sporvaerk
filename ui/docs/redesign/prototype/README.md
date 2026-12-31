# Redesign prototype

A clickable mock of sporvaerk as a finished app, built from `../workflow-settings.csv` and
`../workflow-notes.md`. Open `index.html` in a browser. No build, server or packages. The
current app under `ui/src` is not touched.

## The new flow

- **Library** holds tools, saved layouts and the trash.
- **New tool** is four steps: Photo, Scale, Outline, Save. Name and thickness are asked at Save.
- **Tool page** holds what belongs to a tool: finger holes, outline, depth.
- **One layout editor** serves bin, tray and drawer foam, with the same tools, a 2D plane, a 3D
  view, checks and Export.
- **Settings** holds appearance and the server start-up values.

Each screen shows the main settings. The rest sit under **Advanced**. Every row of the CSV has a
place; `coverage.csv` lists where, and how far it works here.

## Changes to how it behaves

- The preview follows every setting, and Export always uses what is on screen.
- Finger holes are drawn on the 2D plane and can be moved and turned.
- Undo covers holes, turns, trash and removing the last tool.
- Deleting one tool forever asks first. Redrawing a traced outline asks before dropping edits.
- The measured length starts empty. Newest tools list first.
- Canvas: the wheel zooms about the pointer, a drag on empty space pans with the pointer.

## Real and faked

Real: scale maths, smoothing, symmetry, point and finger-hole editing, placing and turning, grid
fit, packing, fit checks, undo, SVG and DXF files.

Faked: paper detection and tracing (the outline always comes from a sample), STL files, the 3D
view (drawn in the browser) and auto-arrange. The fit rules are copied from the server for the
preview and are not a substitute for it.

## What the real app would need from the server

Turn on **Notes** in the header to see these on the controls.

- Change the thickness or cutting smoothness of a saved tool.
- Magnet size and wall thickness on the layout route.
- Positions from auto-arrange.
- Saving tray and foam layouts.
- Changing start-up settings from the app.

Manual grid size, tray size in cells, finger-hole position and angle, thickness
profiles and bin names are already accepted by the server and only lack a screen today.

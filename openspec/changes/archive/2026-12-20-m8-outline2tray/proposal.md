# Outline → SolidCraft tray (Gridfinity bin from the pinned plugin, pockets cut)

## Why

M8: the Tracefinity + SolidCraft combination. Tracefinity traces a photo into an origin-centred
millimetre polygon; SolidCraft is the editable CAD. Nothing turned a traced outline into a 3D
part. `outline2tray` closes that seam without rebuilding Gridfinity: it drives the pinned
SolidCraft **Gridfinity plugin** (`tharje/gridfinity-solidcraft` 1.7.6, `inside` = Solid (for
custom cutouts)) to make the bin, then cuts each traced outline, buffered by the fit clearance,
into the bin's top face. The result is an ordinary SolidCraft design: `bin.sc` stays editable,
and STL, 3MF and STEP are exports.

## What Changes

- New capability `outline2tray`: `nix run .#outline2tray -- --out DIR --tool-depth MM
  OUTLINE.svg...` reads one or more Tracefinity tool SVGs, picks the smallest Gridfinity bin
  (cells = 42 mm, height units = 7 mm, plugin range 2..20) holding every buffered outline with
  the web and a lip margin, writes one padded, y-flipped pocket SVG per tool, a SolidCraft
  command script and a manifest, and runs `solidcraft-cli run` to write `bin.stl`, `bin.step`
  and `bin.sc`.
- `packages.gridfinity-plugin`: the plugin zip as a fixed-output derivation
  (`sha256-20kqiYmoyNls+voKZr5HlTQeDgUw+qjZYKlui9wr88w=`); `outline2tray` installs it into a
  throwaway plugins folder per run, so the app works offline and leaves nothing behind.
- Reuses `outline2foam`'s `load_tracefinity_svg` and `plan` (same SVG contract, same clearance
  buffering, same deterministic shelf packing).
- `tests/test_outline2tray.py` (11 scenarios, no CAD), `tests/test_outline2tray_e2e.py` (6
  scenarios against the real `solidcraft-cli` and the plugin zip in the sandbox):
  `checks.unit-outline2tray`, `checks.e2e-outline2tray`.
- `docs/usage-tray.md`; `DECISIONS.md` D18; `MILESTONES.md` M8; `ARCHITECTURE.md` components,
  data contracts and flake outputs; `docs/workflow.md` produce table.

## Out of scope

- A tray/wall with its own parameter script (the SolidCraft feature API): the bin comes from
  the plugin, which is the point of using an existing plugin.
- Editing the bin's parameters after export: the `.sc` opens in SolidCraft and its pocket cut is
  an ordinary feature; the plugin's own bin parameters are a plugin feature, not editable
  outside it.
- Nesting beyond shelf packing, foam sheets (M2), and RealityScan (M7a, parked D17).

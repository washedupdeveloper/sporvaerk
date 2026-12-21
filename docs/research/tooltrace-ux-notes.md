# tooltrace designer vs the sporvaerk tool editor — UX notes and ideas

Observed on the live tooltrace designer (Storm's session, 2026-12-21) and
`https://www.tooltrace.ai/how-to` (fetched 2026-12-21). Goal: what makes tooltrace feel
smoother, and which pieces translate into Tracefinity 0.12.0 + our patches.

## What tooltrace does that reads well

- **One screen, three steps, always visible**: a top bar with *Select Tools → Configure
  Layout → View Design* and Download / Publish at the right. The user never wonders where
  they are in the flow.
- **Global settings in a short left rail**: Name, Type, Units (mm/in), and *Offset* as four
  plain chips — None / Small / Medium / Large — each explained ("Medium — recommended for
  most tools"), instead of a raw millimetre field. Collapsible *Size* and *Colors*.
- **A simple-shapes palette right under the canvas**: Finger Notch, Circle, Square,
  Rectangle, Rounded Rect, Text — one click arms the shape, then drag. Plus Erase /
  Clear All, Recenter, Zoom (100 % / Fit / ±), Undo / Redo.
- **AI TRACES rail on the right**: Mode (Fast / Detail), Paper (Letter / A4), the list of
  tool cards, and the two actions (+ Add Tool, Import Tools). Tracing is a click on the
  tool, with extra clicks to refine the outline.
- **Per-tool cards** (hover the tool in the sidebar): preview, Duplicate, Delete, Enforce
  symmetry, Angle, Pocket Depth — with "Default" shown when the tool follows the design
  value and a reset arrow once overridden. "The tray is as tall as its deepest tool."
- **Plain-language explanations** in the help text and tooltips ("Thin, flat tools like
  wrenches and hex keys are easier to pinch out of a shallower pocket").
- **Auto-save**, **My Library**, community, publish/ratings (out of scope for a local tool).

## What sporvaerk already matches (Tracefinity + our patches)

- Paper auto-detection (4 sizes), tool library/reuse, per-tool and per-hole depth
  overrides, mirror/symmetry editing, rotation snapping (7° window), nest/optimise layout,
  STL/3MF/SVG/DXF/PDF outputs (PDF size-check via outline2foam), finger slot speedily
  draggable with three shapes + typed parameters (M18/M19).

## Ideas, ranked by value for the Tracefinity flow

1. **Offset as named chips** (None / 1.5 / 3 / 4.5 mm) with one-line explanations next to
   the bin's `cutout_clearance` — the number stays editable, the chips are the quick path.
2. **A "Finger notch" quick-add** in the cutout menu label and a hint that it can be drawn
   anywhere on the canvas, not just at the edge (Tracefinity allows any position).
3. **Default / overridden markers** with a reset arrow for `depth_override` on a hole and
   on a tool, exactly like tooltrace's pocket-depth field.
4. **Units switch (mm/in)** for the readouts and parameter fields (display only).
5. **Per-tool card in the bin editor**: a small list of placed tools with a preview, the
   pocket depth (with default/reset), and duplicate — Tracefinity's bin sidebar is thin
   compared with tooltrace's cards.
6. **Always-visible step indicator** in the bin editor: Tools → Layout → 3D → Download.
7. **"Configure Layout" as an explicit step**: after the CAD is generated, show the 3D view
   with a Download button rather than generating on every change (Tracefinity generates on
   demand already; the wording could be clearer).
8. **Plain-language presets for the pad/slot**: e.g. a "printable finger notch" preset
   button in the cutout panel that fills Length 40 / Thickness 24 (M19 defaults).

# Proposal — m41-measure-snap-to-tool-outline

## Why

The point-to-point Measure step asks the user to drag two handles onto the ends of a known
length on the tool, but on a phone photo of pliers the edge is a 1-2 px line: the handles are
dropped a few pixels off and the scale is wrong by a few percent. The user asked for the
handles to snap to the tool's outer edge so the measured span is flush with the tool.

## What Changes

- `frontend/src/lib/toolOutline.ts` (new): the tool outline in the photo — border-connected
  background fill (colour-step tolerance so a gradient or shadow joins it), the rim of the
  foreground region(s) at least a quarter of the largest region's size, and a dotted
  silhouette path; `nearestOutlinePoint` for the snap (14 screen px radius);
  `loadToolOutline` reads the photo through a downscaled canvas (at most 1400 px).
- `frontend/src/components/ImageHandleEditor.tsx`: an optional `snapToToolOutline` prop;
  when set, the outline is drawn under the handles and a dragged handle snaps to the nearest
  outline point within the radius; otherwise the pointer position is kept.
- `frontend/src/components/ReferenceScaleEditor.tsx`: turns `snapToToolOutline` on, so both
  the trace Measure step and the thickness dialog's reference and thickness handles snap.
- tests: `frontend/src/lib/toolOutline.test.ts` (8) and
  `frontend/src/components/ReferenceScaleEditor.test.tsx` (2).
- patch `patches/tracefinity-measure-snap-outline.patch` registered in `nix/tracefinity.nix`
  beside the two new vitest files.

## Capabilities

- **Modified Capabilities**: `specs/tracefinity/spec.md` — one ADDED requirement: the measure
  pair snaps to the tool outline.

## Impact

- Frontend only; no API, schema or STL change. The e2e server path is unchanged.

## Out of scope

- The snap is local (nearest rim point within the radius), not a projection onto an edge
  segment; at 1400 px work resolution the rim is dense enough that the difference is sub-mm.
- The paper corner editor does not snap (paper edges are the target there).
- The outline is not sent to the server nor used for tracing; the tracer keeps its own mask.

# Proposal — m43-measure-axis-line

## Why

M42's tip and back were the mean of the rim points near each extreme. On a real tool the rim
is not balanced: the handle end is 60 px tall while the jaw end is 10 px, so the two ends landed
on different heights (119.8 px apart on the user's 1400 px work image) — the measure span ran
diagonally and read a longer distance than the tool. And the dotted silhouette drawn around the
rim reads as a scatter of dots rather than a line to align to.

## What Changes

- `frontend/src/lib/toolOutline.ts`: `toolExtremes` returns both ends on the tool's axis centre
  line — the middle of the rim's extent across the axis, at each axis extreme — so the pair is
  one straight line and its span is the tool's length. `outlinePath` is removed (the rim is no
  longer drawn).
- `frontend/src/components/ImageHandleEditor.tsx`: draws a straight dashed axis guide from the
  back to the tip (`data-testid="tool-axis"`) and clean crosshair markers (`tool-tip`,
  `tool-back`) instead of the dotted rim; the rim stays a snap target.
- tests: `lib/toolOutline.test.ts` — the unbalanced-rim test (handle end 60 px tall, jaw end
  10 px) pins both ends to the same y = 30; the `outlinePath` test is dropped.
  `components/ReferenceScaleEditor.test.tsx` — the axis guide's line joins (100, 20) and
  (100, 180).
- patch regenerated; `nix/tracefinity.nix` bundle marker `tool-outline` → `tool-axis`.

## Capabilities

- **Modified Capabilities**: `specs/tracefinity/spec.md` — the measure snap requirement (a
  straight guide, not a dotted rim) and the tip/back requirement (ends on the centre line).

## Impact

- Frontend only; no API, schema or STL change.

## Out of scope

- The tip and back are the two ends of the long axis; on a tool with two separate prongs the
  point between them is still the centre line rather than either prong.
- The rim is still a snap target but is no longer drawn.

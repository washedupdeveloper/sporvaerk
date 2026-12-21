# Padding means a rib around each pocket, measured on the cut pocket

## Why

The first Nest implementation packed the raw outline and grew the grid by clearance +
padding, so the padding was measured from the outline rather than from the pocket the
generator cuts. With smoothing on (the default) the cut pocket is eroded by up to 1 mm
from the outline, and the packer allowed two footprints to touch rather than keeping the
rib: with clearance 5 and padding 5 the generated STL showed pockets 3.99 mm apart instead
of 5 mm, and tools that had not been nested were left at a 3.36 mm gap with no warning.

The owner's definition: padding is the solid material around each tool. It is the rib
between two pockets — not twice the padding between two tools — and the same padding from
each pocket to the bin wall. It is a constraint, not just a Nest input.

## What Changes

- `services/nesting.py` (in `patches/tracefinity-bin-layout.patch`):
  - packs the **pocket** (smoothed outline + clearance, passed in by the route) rather than
    the raw outline, grown by `padding/2` for the footprint;
  - grid formula is `ceil((pocket_span + 2*inset + 2*padding + 0.5) / 42)`;
  - `padding_violations` / `layout_violations` measure the rib on the pockets and the wall
    margin from the pocket edge (`inset + padding`), and report readable messages.
- `api/routes.py` `POST /api/bins/{id}/nest`: builds each `NestInput` from the library
  outline (angle 0) plus the generator's pocket, so Nest is idempotent and a reload
  reproduces the layout exactly; finger holes and rings come from the library too.
- frontend `lib/padding.ts`: outline-based equivalents (`requiredToolGap = 2*clearance +
  padding`, `requiredWallMargin = inset + clearance + padding`, halo radius `clearance +
  padding/2`), `paddingViolations`, `placementIsValid`, `clampTranslation`.
- `BinEditorCanvas`: draws the pocket band, the keep-out halo per tool, and the padding
  boundary rect; `BinEditor`: a drag is clamped at the padding limit (a layout already
  breaking the padding stays movable so it can be fixed); `binpage`: padding violations
  banner, a Dimensions row showing `Padding <gap> mm · wall <margin> mm`, and an automatic
  re-nest once when the padding or clearance slider change leaves a gap that breaks it.
- `BinConfigurator`: Padding help text states the semantics (rib is the padding, each tool
  keeps half).
- tests: `tests/test_tracefinity_nesting.py` (+ `test_padding_is_the_rib_between_pockets_
  not_twice_it`, `test_layout_violations_flags_a_gap_below_the_padding`), `padding.test.ts`
  (7 tests), e2e measures the cut-pocket gap.
- docs `docs/usage-tracefinity.md`, DECISIONS D23, spec delta (MODIFIED requirements).

## Out of scope

- Changing upstream's smoothing or clearance.
- Re-nesting on load (a bin saved with a violation shows the banner; the user presses Nest
  tools or moves a tool).

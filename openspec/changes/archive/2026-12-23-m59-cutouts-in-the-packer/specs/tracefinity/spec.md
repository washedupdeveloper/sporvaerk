# Tracefinity spec delta — m59

## ADDED Requirements

### Requirement: A finger hole is part of its tool's keep-out in the layout

Nest and Optimise layout MUST keep every placed tool's finger-hole footprints inside the wall
keep-out (`inset + clearance + padding`) and at least `2 × clearance + padding` from another
tool's outline, and MUST size the grid to hold them; a hole reaching past its tool's outline is
packed with it, not left to protrude.

#### Scenario: A dish past the outline keeps the wall keep-out

- **WHEN** a 100 x 50 tool with a sphere dish r15 at the middle of its top edge is nested and
  optimised at padding 0
- **THEN** the dish's footprint is at least `inset + clearance + padding` from every bin edge
  and `layout_violations` reports nothing

#### Scenario: The grid grows to hold the dish

- **WHEN** the dish reaches 20 mm past the top edge of a 100 x 50 tool
- **THEN** the packed grid is three units tall for both nest and optimise

#### Scenario: The dish keeps the padding to another tool

- **WHEN** two identical 120 x 30 tools, each with a dish r10 on its right edge, are packed at
  2 mm padding and 1 mm clearance
- **THEN** each dish is at least `2 × clearance + padding` from the other tool's outline
  (and from the other dish)

### Requirement: Auto-size, add-tool and the padding banner see a tool's cutouts

With auto-size on, the bin page MUST size the grid to include each placed tool's finger-hole
footprints; adding a tool MUST size and centre it by its outline and its cutouts; the padding
banner MUST flag a cutout inside the wall padding or closer to another tool than the outline
gap; and a bin created from tools MUST be sized to include their cutouts.

#### Scenario: The layout extent reaches over the cutouts

- **WHEN** a tool spans x 10..80, y 10..40 and holds a circle cutout r12 at (70, 45)
- **THEN** `layoutExtentMm` reports maxX 82 and maxY 57

#### Scenario: A cutout breaks the wall margin

- **WHEN** a tool at the wall limit holds a dish r10 centred at (12, 40)
- **THEN** `paddingViolations` reports one wall violation

#### Scenario: A cutout breaks the gap to another tool

- **WHEN** a dish r5 on the first tool's right edge reaches within 2 mm of the second tool's
  outline at 5 mm padding
- **THEN** `paddingViolations` reports one tool-gap violation

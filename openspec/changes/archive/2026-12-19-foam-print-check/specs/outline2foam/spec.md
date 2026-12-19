## ADDED Requirements

### Requirement: The printed sheet carries a print-scale check

The sheet SVG MUST be a page 22 mm taller than the drawer whose panel sits at the top, and
the space below it MUST carry a 100 mm ruler, a 3 in (76.2 mm) ruler and an instruction to
print at 100 %; the DXF cut file MUST NOT contain the rulers.

#### Scenario: Ruler lengths are exact

- **WHEN** `sheet.svg` is written for a 500 × 400 mm drawer
- **THEN** the line with id `ruler-100mm` spans 100.0000 user units, the line with id
  `ruler-3in` spans 76.2000, the SVG is `500mm` wide and `422mm` tall, and the panel
  rectangle is still `500 × 400` at the top of the page

#### Scenario: The 100 mm bar is ticked every millimetre

- **WHEN** the tick lines attached to the 100 mm ruler are read from the SVG
- **THEN** there are 11 long ticks at x = 5 + 10k for k = 0..10 and 90 short ticks at 1 mm
  intervals

#### Scenario: The instruction is on the page

- **WHEN** the text of `sheet.svg` is read
- **THEN** it contains `PRINT AT 100%` and both ruler names `100 mm` and `3 in`

#### Scenario: The manifest reports the page and rulers

- **WHEN** `manifest.json` is read after a run with a 500 × 400 mm drawer
- **THEN** `page` is `{width: 500, height: 422, panel_y: 22, check_strip_mm: 22}`, `panel` is
  still `{width: 500, height: 400}` and `rulers` lists lengths 100.0 and 76.2 mm

#### Scenario: The cut file has no rulers

- **WHEN** `sheet.dxf` is read after a run
- **THEN** its layers are only `panel`, `pocket` and `label` and its model space holds only
  `LWPOLYLINE` and `TEXT` entities (no `LINE` that a cutter would follow)

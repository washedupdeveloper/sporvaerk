## MODIFIED Requirements

### Requirement: A mask ring is smoothed at a caller's level

The tracing crate MUST reduce each traced ring and hole in millimetres to vertices a person can
drag, at a level in 0..1 (default 0.5): Douglas-Peucker at `0.2 + level * 0.4` mm, then neighbours
closer than 1 mm thinned, then edges longer than 15 mm split evenly. A finer level MUST keep more
points, the ring MUST stay centred on its bounding box, and the pocket's own smoothing rule MUST
NOT change.

#### Scenario: The smoothing level sets how many corners the ring keeps

- **WHEN** a mask ring with sawtooth steps is traced at level 0 and at level 1
- **THEN** the level-1 outline has fewer points than the level-0 outline, and both stay centred

#### Scenario: A traced ring has no clusters and no bare sides

- **WHEN** a 200 mm handle shape with 2 mm corner radii and sides bowed by 0.8 mm is traced at
  levels 0, 0.5 and 1
- **THEN** every edge is between 1 and 15 mm long

#### Scenario: A traced ring follows the mask edge

- **WHEN** the same shape is traced at level 0.5
- **THEN** no point of the mask's edge is more than 0.6 mm from the outline

#### Scenario: A symmetric trace keeps the same spacing

- **WHEN** a mask is traced with symmetry on
- **THEN** every edge is between 1 and 15 mm long and the self-mirror IoU is at least 0.999

### Requirement: A trace may enforce symmetry

`POST /api/traces/{id}/trace` MUST accept an optional `symmetrize` boolean (default false).
When it is true the outline MUST be enforced mirror-symmetric, by reducing one averaged half and
mirroring it, and the answer MUST carry `symmetrize: true` and
`symmetry { angle_deg, through: [x, y], score }`, where `score` is the raw ring's self-mirror IoU in 0..1. The stored outline MUST be the
symmetric one. When the stored mask's ring cannot be split by an axis the answer MUST be
409 with a reason.

#### Scenario: A trace with symmetry on reports the fitted axis

- **WHEN** a scaled session is traced with `{"symmetrize": true}`
- **THEN** the answer's `symmetrize` is true, `symmetry.score` is between 0 and 1, and the
  outline's self-mirror IoU is at least 0.999

#### Scenario: A trace with symmetry off is unchanged

- **WHEN** a trace is asked with `{}` or `{"symmetrize": false}`
- **THEN** `symmetrize` is false, no `symmetry` object is returned, and the outline is the
  reduced mask ring, not mirrored

## ADDED Requirements

### Requirement: A bin that cannot be built as asked is refused

Every bin route MUST answer 409 for a height that leaves no room for a 5 mm pocket, a grid over
25 cells a side or 100 in all, a negative or oversized clearance, a magnet hole wider than 7.6 mm
or deeper than the base, and a notch or channel of no size or wider than the largest bin. The
one-tool auto-size MUST count the fit clearance.

#### Scenario: A one-unit bin is refused

- **WHEN** a bin of 1 height unit is generated
- **THEN** the answer is 409

#### Scenario: The one-tool fit leaves room for the clearance

- **WHEN** a 31 mm wide tool is binned at the default clearance and margin
- **THEN** the grid is 2x1

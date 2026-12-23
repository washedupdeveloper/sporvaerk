# Tracefinity spec delta — m63

## ADDED Requirements

### Requirement: A tool's thickness is a profile along an axis, not one number

A tool MUST be able to carry a thickness profile measured from a side photo: stations along a
stored axis (`axis_deg`, degrees CCW from +x in the tool frame), a depth step, and the merged
depth bands. The axis defaults to the tool outline's long axis but MUST be settable to any
direction, the station count and the direction of the side photo (flip) MUST be settable, and
the profile MUST NOT claim a thickness above the tool's measured thickness.

#### Scenario: The Wera-shaped screwdriver

- **WHEN** a side photo of a 33 mm handle tapering to a 13 mm bit holder is measured with
  the default 16 stations along the long axis
- **THEN** the tool stores 16 stations, the thickest 33.0 mm, the thinnest 13.0 mm, and
  `axis_deg` equal to the outline's long axis

#### Scenario: The axis is a parameter, not an assumption

- **WHEN** the profile is measured with `axis_deg` set to the outline's long axis plus 90, or
  with flip on
- **THEN** the stations span the tool's extent along that axis, and flip reverses the order
  of the stations without moving their positions

#### Scenario: A tilted side photo

- **WHEN** the side silhouette is photographed at an angle
- **THEN** its own long axis is found and the station thicknesses are the same as square-on

### Requirement: The pocket floor follows the thickness profile

A tool with a profile MUST have its pocket cut in bands: the outline between two positions
along the profile axis, extruded to that band's depth. The depth at a station MUST be
`(t_max + t(u)) / 2` rounded up to the step; equal adjacent bands MUST merge; no band MUST be
deeper than `t_max`. An explicit depth override MUST cap every band. A tool with no profile,
or one whose stations all ask for the flat depth, MUST cut one flat pocket as before.

#### Scenario: Handle thick, chuck thin

- **WHEN** a 120 mm tool whose profile is 30 mm over its handle half and 12 mm over its bit
  holder half is cut
- **THEN** the handle band is 30 mm deep, the bit-holder band is 21 mm deep and 9 mm above the
  handle floor, and the two bands share an edge

#### Scenario: An override caps the bands

- **WHEN** the same tool is placed with a depth override of 16 mm
- **THEN** the whole pocket is 16 mm deep and flat; nothing is cut below 16 mm

#### Scenario: No profile means the old pocket

- **WHEN** a tool with only a measured thickness (no profile) is cut
- **THEN** the pocket is one flat extrusion at the resolved depth, byte-for-byte the geometry
  of the previous milestone

### Requirement: The depth step is the knob for foam and printing

The profile MUST carry a depth step (`step_mm`, 0.1 mm by default) and every band depth MUST
be rounded up to a multiple of it, so a coarse step collapses the profile into the few levels
a foam knife can cut and a fine step follows a printer's layers.

#### Scenario: A 0.1 mm step versus a 2 mm step

- **WHEN** the 33/13 mm profile is quantised at 0.1 mm and at 2 mm
- **THEN** the depths are 33.0 and 23.0 mm at 0.1 mm, and 34.0 and 24.0 mm at 2 mm

### Requirement: The profile travels with the tool and its placement

The profile MUST be synced from the library tool to every placement, the band edges MUST be
placed by fraction of the outline's own extent along the axis (not by its vertices), and the
axis MUST turn with the placement's rotation, so smoothing, clearance, the bin offset and a
rotation cannot move a level.

#### Scenario: A rotated placement

- **WHEN** a tool with a profile is placed and rotated 90 degrees
- **THEN** the generator's axis is the stored axis plus 90 degrees and the bands still cut the
  same two levels at the same fractions of the tool

#### Scenario: A denser outline

- **WHEN** the same profile is cut on the outline and on a smoothed, clearance-buffered,
  denser outline
- **THEN** the level edge sits at the same position along the tool on both

## ADDED Requirements

### Requirement: Bevels stay inside the interior

Every top-edge bevel (pocket, finger hole, channel) MUST be clipped to the bin interior.

#### Scenario: A pocket that fills the interior has no bevel

- **WHEN** a pocket covering the whole interior is built with a 4 mm chamfer
- **THEN** the solid equals the one built without a chamfer

### Requirement: End depth bands reach the pocket ends

The first and last depth band of a profiled pocket MUST extend past the pocket's ends.

#### Scenario: Stations near the middle still cut the whole pocket

- **WHEN** a pocket is profiled with stations at 0.45 and 0.55 of its length
- **THEN** the pocket is cut from end to end

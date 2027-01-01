## ADDED Requirements

### Requirement: A label gives way to a pocket's margin ring

A label MUST NOT enter any pocket's margin ring (the pocket grown by `padding / 2`):
`margin::label_shifts` takes the label footprint boxes and their keep-out bounds, pushes each
label out of every ring using the same `separate` and `axis_push` moves `tool_margin_shifts`
uses for tools (the pockets are the anchors, the label gives way), and returns None when a
label cannot be settled in 32 passes.

#### Scenario: A label on a pocket is pushed clear of the margin

- **WHEN** a 20 x 10 label sits on a 40 x 40 pocket at padding 5
- **THEN** it moves out of the pocket's margin ring

#### Scenario: A label that cannot keep the margin gives up

- **WHEN** the pocket's margin ring fills the label's keep-out
- **THEN** `label_shifts` answers None

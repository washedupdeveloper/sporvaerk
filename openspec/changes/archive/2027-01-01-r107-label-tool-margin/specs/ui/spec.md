## ADDED Requirements

### Requirement: A dragged label stops at another tool's margin band

While dragging a label the plane MUST refuse a preview whose anchor lies inside another
tool's margin band (the same ring a dragged tool stops at), keeping the last valid preview.

#### Scenario: A label drag into a tool's band stops

- **WHEN** a label is dragged so its anchor would sit inside a tool's margin ring
- **THEN** the preview stays at its last position outside every band

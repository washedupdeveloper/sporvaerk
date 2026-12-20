## MODIFIED Requirements

### Requirement: The layout JSON conforms to the documented schema

The layout document MUST carry `schema: "sporvaerk-layout/1"` and the fields documented in
`docs/usage-layout.md`, and the app MUST validate an existing document with `--check`,
exiting 0 when valid and 2 with named errors when not.

#### Scenario: A produced layout validates

- **WHEN** `--check` is run on the layout just written
- **THEN** it exits 0 and reports the bin and foam pocket counts

#### Scenario: A corrupted layout is refused by field

- **WHEN** `pocket_count` no longer matches the pocket list, `drawer` is missing, or a bin
  column range exceeds the drawer width
- **THEN** `--check` exits 2 and stderr names `pocket_count`, `drawer` or the column range

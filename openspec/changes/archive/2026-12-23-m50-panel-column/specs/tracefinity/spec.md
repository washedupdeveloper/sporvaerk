# Tracefinity spec delta — m50

## ADDED Requirements

### Requirement: Floating panels on the tool editor page stack in columns

The tool editor page MUST place its floating cards in two flex columns — the breadcrumb and
Projects cards in the left column, the Side profile card in the right column — and the
selected cutout's parameter panel MUST render in the right column under the Side profile
card, so no panel covers another or the centred toolbar. A standalone tool editor with no
host keeps the panel anchored at the right edge. The toolbar MUST stay between the columns.

#### Scenario: The two columns hold their cards in flow

- **WHEN** the tool editor page is rendered
- **THEN** an `editor-left-column` flex column holds the breadcrumb and the Projects card,
  and an `editor-right-column` flex column holds the Side profile card and a panel slot

#### Scenario: The cutout panel stacks under Side profile

- **WHEN** a cutout is selected in the tool editor page
- **THEN** the parameter panel is a descendant of the right column and comes after the Side
  profile card in it

#### Scenario: The standalone editor still shows the cutout panel

- **WHEN** the tool editor is rendered without a panel host (as the component tests do)
- **THEN** the parameter panel is still rendered and its fields can be typed into

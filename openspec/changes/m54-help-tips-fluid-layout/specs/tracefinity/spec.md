# Tracefinity spec delta — m54

## ADDED Requirements

### Requirement: Every option with a caveat carries a ? that explains it

An option whose meaning is not evident MUST offer a "?" (`aria-label="About <option>"`)
whose tooltip explains it on hover and on keyboard focus. BinConfigurator's controls, the
bin's Dimensions rows (Width, Depth, Height, Padding), the 3D preview header and the flow
strip MUST carry one; the configurator's toggles MUST be switches (`role="switch"`,
`aria-checked`).

#### Scenario: The "?" is a named trigger with a tooltip

- **WHEN** a HelpTip with label "Clearance" renders
- **THEN** a button named "About Clearance" exists and the tooltip element carries the
  explanation, hidden by opacity until hover or focus

#### Scenario: The bin page's figures and preview can be explained

- **WHEN** the bin page is rendered
- **THEN** "About Width", "About Depth", "About Height", "About Padding", "About the 3D
  preview" and "About Clearance" exist, and the Height explainer mentions the 7 mm unit

#### Scenario: The flow strip explains itself

- **WHEN** the flow strip renders
- **THEN** an "About the flow" button exists and the step list still has four steps

### Requirement: Panel and sidebar widths follow the window

The tool editor's two panel columns and the bin's settings sidebar MUST take their width
from the CSS variables `--tool-left-col`, `--tool-right-col` and `--bin-sidebar-w`
(`clamp()` values), and the editor's toolbar band MUST stay between the columns by reading
the same two variables. Full-bleed pages MUST size themselves with `100dvh`.

#### Scenario: The columns and the band share the variables

- **WHEN** the tool page and the editor render
- **THEN** the left column is `w-[var(--tool-left-col)]`, the right
  `w-[var(--tool-right-col)]`, and the toolbar band is
  `left-[calc(var(--tool-left-col,280px)+50px)]`,
  `right-[calc(var(--tool-right-col,240px)+28px)]`

#### Scenario: The bin sidebar takes its width from the variable

- **WHEN** the bin sidebar is expanded
- **THEN** its width class is `w-[var(--bin-sidebar-w)]`

#### Scenario: The pages fill the dynamic viewport

- **WHEN** the tool page and the trace page render
- **THEN** their root uses `h-[calc(100dvh-44px)]`

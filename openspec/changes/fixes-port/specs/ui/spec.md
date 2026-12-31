## MODIFIED Requirements

### Requirement: The drawer's parameters are sliders and switches that fill its width

The drawer MUST lay each group's parameters in a wrapping row that fills it before stacking.
Each numeric parameter MUST be a slider beside its typed field, carrying `data-testid`
`<field>-slider`: height units (2–20, step 1), cutout depth (5 mm to API's
`x-sporvaerk-max-depth-mm` ceiling, step 0.25), clearance (0–5 mm, step 0.05), top chamfer
(0–5 mm, step 0.25). Stacking lip and magnets MUST be `role="switch"` switches.

#### Scenario: A slider and its field hold one value

- **WHEN** the user drags the Height units slider to 6 before a grid exists, with the default 5 mm outer margin
- **THEN** the Height units field reads 6 and the Dimensions summary reads `6 u · margin 5 mm · grid fits automatically`

#### Scenario: The depth slider stops at the API's ceiling

- **WHEN** a bin answer carries `x-sporvaerk-max-depth-mm` 21.2500
- **THEN** the Cutout depth slider spans 5 to 21.25 mm, and typing 30 into its field leaves the field at 30 with the thumb clamped to 21.25

#### Scenario: A switch toggles a base option

- **WHEN** the user clicks the magnets switch
- **THEN** it is unchecked (`role="switch"`) and the Base summary reads `stacking lip · no magnets`

### Requirement: The 2D plane zooms and pans

The 2D layout plane MUST zoom with the wheel about the cursor (50% to 2000%, the trace
editor's range) and with −/+/Fit buttons stepping about the centre, showing the percentage; a
drag on the floor MUST pan one screen pixel per pointer pixel. Neither zoom nor pan is bounded
by the bin, and the fit view MUST sit clear of the toolbar. A pocket, channel or handle MUST still be hit
where it is drawn at any zoom, and handles MUST keep their on-screen size. A new grid MUST
return to the fit view.

#### Scenario: The wheel zooms about the cursor

- **WHEN** the user scrolls over the plane
- **THEN** the view zooms about the cursor and the readout shows the percentage

#### Scenario: The floor drags the view

- **WHEN** the user drags the floor
- **THEN** the content follows the pointer, past the bin too, and the cursor shows grabbing

#### Scenario: The buttons step the zoom

- **WHEN** the user presses +, − or Fit
- **THEN** the view steps about the centre and Fit returns to 100%

#### Scenario: A pocket is still hit at a zoom

- **WHEN** a pocket is dragged at 200%
- **THEN** the placement follows the pointer in millimetres

#### Scenario: A new grid returns to fit

- **WHEN** the bin's grid changes
- **THEN** the zoom returns to 100%

## ADDED Requirements

### Requirement: The scale step says when no paper is found

With no sheet detected and nothing scaled, the scale step MUST open on Caliper measure and say so.

#### Scenario: A white background

- **WHEN** a photo whose background is white to all four sides is uploaded
- **THEN** the step opens on Caliper measure with the "No paper found" notice

### Requirement: The 3D view refits when the model changes size

The camera MUST refit when the model's radius differs from the one it was fitted to.

#### Scenario: A bin grows

- **WHEN** a rebuild gives a larger bin
- **THEN** the whole bin is in view

### Requirement: A chamfer must be a number

The bin view MUST refuse a chamfer that is not a number of 0 or more, with a message.

#### Scenario: Letters in the chamfer field

- **WHEN** the chamfer field holds `abc`
- **THEN** no request is posted and the message names the chamfer

### Requirement: A channel can be turned on the plane

A channel that has a direction (every shape but circle and cylinder) MUST carry a turn handle
(`data-testid` `channel-rotate-<i>`): a drag turns it to any angle, snapped near a quarter turn
unless Shift is held, and a click turns it 90 degrees. The reset handles MUST NOT look like a
turn handle.

#### Scenario: A click turns a channel a quarter

- **WHEN** the user presses a channel's turn handle without dragging
- **THEN** the posted channel keeps its centre, clamped, and its rotation grows by 90

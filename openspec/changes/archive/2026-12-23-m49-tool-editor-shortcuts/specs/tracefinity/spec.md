# Tracefinity spec delta — m49

## ADDED Requirements

### Requirement: The tool editor has keyboard shortcuts, shown on its buttons

The tool editor MUST bind one key per toolbar mode and action (see the scenarios below),
each running the same handler as its button, ignored while focus is in a text field, and
shown on that button and in the `?` list. A mode whose button is disabled MUST NOT be
entered by key.

#### Scenario: V, A and X switch between the point modes

- **WHEN** A is pressed, then X, then V
- **THEN** the Add point button reads pressed, then Remove, then Select

#### Scenario: P, Q and O pick a cutout; N drops a finger notch

- **WHEN** P, Q and O are pressed in turn, then N
- **THEN** the cutout button reads Pill, Rounded square, Sphere, and N adds one 44 × 26 mm
  stadium cutout and returns to Select

#### Scenario: R turns the outline and Shift+R turns it back

- **WHEN** R is pressed with a 20 × 10 outline then Shift+R
- **THEN** the corner (0, 0) lands at (15, -5) clockwise and at (5, 15) counter-clockwise

#### Scenario: Delete removes the selected cutout

- **WHEN** a cutout is selected and Delete is pressed
- **THEN** the cutouts are empty

#### Scenario: Escape clears the selection and returns to Select

- **WHEN** a cutout is selected in Add point mode and Escape is pressed
- **THEN** Select reads pressed, the Delete button is gone, and no cutout changed

#### Scenario: The tool editor's shortcut list opens with ? and closes with Escape

- **WHEN** `?` is pressed, then Escape
- **THEN** a dialog listing "Finger notch", "Pill cutout" and the Cutouts group appears and
  is gone after Escape

#### Scenario: A key typed into a field is not a shortcut

- **WHEN** A or Backspace is pressed with focus in an input
- **THEN** the mode does not change and no cutout is deleted

### Requirement: History keys answer Ctrl+Y and ignore text fields

Undo and redo in the tool editor and the polygon editor (`useHistory`) and in the bin editor
MUST answer Ctrl/Cmd+Z (undo), Ctrl/Cmd+Shift+Z and Ctrl/Cmd+Y (redo), and MUST do nothing
while focus is in an input, textarea, select or contenteditable.

#### Scenario: Ctrl+Y redoes after an undo

- **WHEN** a change is made, undone, and Ctrl+Y is pressed
- **THEN** the change is redone

#### Scenario: Ctrl+Z in a field does not undo

- **WHEN** Ctrl+Z is pressed with focus inside an input
- **THEN** nothing is undone

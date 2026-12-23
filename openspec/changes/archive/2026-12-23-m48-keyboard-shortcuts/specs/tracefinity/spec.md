# Tracefinity spec delta — m48

## ADDED Requirements

### Requirement: The bin editor has keyboard shortcuts, shown on its buttons

The bin editor MUST bind V (select tool), T (text tool), C (channel), G (snap), Delete and
Backspace (delete the selected tool, cutout or label), R and Shift+R (rotate 90°
clockwise/counter-clockwise), Ctrl/Cmd+D (duplicate the selected tool), Escape (deselect)
and `?` (open the shortcut list). Each shortcut MUST run the same handler as its toolbar
button, MUST be ignored while focus is in a text field, and MUST be shown on that button
and listed in the `?` dialog.

#### Scenario: T picks the text tool and V goes back to Select

- **WHEN** T is pressed, then V
- **THEN** the Text button reads pressed after T and the Select button after V

#### Scenario: Backspace deletes the selected cutout alone

- **WHEN** a cutout is selected and Backspace is pressed
- **THEN** the tool keeps its outline and its other cutout, and the selected cutout is gone

#### Scenario: Delete removes the selected tool

- **WHEN** a placed tool is selected and Delete is pressed
- **THEN** the bin holds no placed tool

#### Scenario: Escape clears the selection without deleting

- **WHEN** a tool is selected and Escape is pressed
- **THEN** nothing changes in the bin and the tool is no longer selected

#### Scenario: R and Shift+R turn the selection ±90°

- **WHEN** R is pressed with a tool at 0° and Shift+R after
- **THEN** the tool's rotation is 90° then 270° (a quarter turn clockwise, then back)

#### Scenario: Ctrl+D duplicates the selected tool

- **WHEN** Ctrl+D is pressed with a placed tool selected
- **THEN** the page's duplicate handler is asked for that tool's id

#### Scenario: The shortcut list opens with ? and closes with Escape

- **WHEN** `?` is pressed, then Escape
- **THEN** a dialog listing "Keyboard shortcuts" appears (with "Delete selection" and
  "Backspace" rows) and is gone after Escape

#### Scenario: A key typed into a field is not a shortcut

- **WHEN** T or Backspace is pressed while focus is in an input
- **THEN** the active tool does not change and nothing is deleted

#### Scenario: Every shortcut is on its button

- **WHEN** the toolbar is rendered
- **THEN** the Select, Text, Channel and Snap buttons show their key chip and carry
  `aria-keyshortcuts`, and a "Keyboard shortcuts" button opens the list

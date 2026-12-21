## ADDED Requirements

### Requirement: Undo and redo in the bin editor

The bin editor MUST keep a history of bin states (placed tools, text labels, bin config). Every committed change is one entry; a drag is one entry recorded when it ends; Nest, Optimise and Add tool each add one; loading the bin resets the history. Undo (the button or Ctrl+Z outside a text field) restores the previous state, Redo (button or Ctrl+Shift+Z) the next, both disabled at the ends of the stack, and a new change drops the redo branch.

#### Scenario: Undo walks back and redo walks forward

- **WHEN** two changes are committed and Undo is called twice, then Redo twice
- **THEN** the states come back in order and a further Undo or Redo returns nothing

#### Scenario: One drag is one undo step

- **WHEN** a drag commits several intermediate states between its start and its end
- **THEN** nothing is undoable until the drag ends, and one Undo then returns to the state before the drag

#### Scenario: A new change drops the redo branch

- **WHEN** an Undo is followed by a new commit
- **THEN** Redo is disabled

#### Scenario: Loading the bin resets the history

- **WHEN** the history is reset to the loaded bin
- **THEN** Undo and Redo are both unavailable

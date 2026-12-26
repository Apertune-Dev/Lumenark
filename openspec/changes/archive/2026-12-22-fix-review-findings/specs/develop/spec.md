# Develop Spec Delta

## ADDED Requirements

### Requirement: Undo and Redo

The system SHALL undo and redo edits of the open photo step by step. Everything
between pressing and releasing the mouse button SHALL be one step. Steps SHALL be
kept while the photo is open. This is a first part of the history stack.

#### Scenario: Undo a slider drag
- **WHEN** a user drags a slider and then presses Ctrl+Z (Cmd+Z on macOS)
- **THEN** the slider SHALL return to where it was before the drag

#### Scenario: Undo deleting a layer
- **WHEN** a user deletes a masked layer and undoes that
- **THEN** the layer SHALL be back at its place, including its mask

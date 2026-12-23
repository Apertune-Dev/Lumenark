# UI Framework Spec Delta

## ADDED Requirements

### Requirement: Functions Are Visible

Every function SHALL be available through a visible control or a right-click menu.
Keys and gestures SHALL only be shortcuts for them. Selecting several items with
Ctrl (Cmd on macOS) or Shift is excepted.

#### Scenario: Show a mask without the keyboard
- **WHEN** a user switches on "Show mask"
- **THEN** the mask of the selected layer SHALL stay visible until it is switched off

#### Scenario: Erase without the keyboard
- **WHEN** a user chooses "Erase" and drags on the photo
- **THEN** the stroke SHALL remove from the mask

#### Scenario: Zoom while painting
- **WHEN** a user clicks a zoom button while the brush is active
- **THEN** the zoom SHALL change and nothing SHALL be painted

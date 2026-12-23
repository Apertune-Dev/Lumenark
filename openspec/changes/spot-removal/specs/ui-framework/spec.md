# UI Framework Spec Delta

## ADDED Requirements

### Requirement: Repair Tool

The tool bar SHALL have a tool for repairs (Q). While it is active, all repairs SHALL be shown as
outlines on the photo, and their settings SHALL replace the content of the tabs beside it.

#### Scenario: Select a repair
- **WHEN** a user clicks on the outline of a repair or inside it
- **THEN** its source SHALL be shown, and the settings SHALL change this repair

#### Scenario: Move
- **WHEN** a user drags a repair or its source
- **THEN** only the dragged one SHALL move, and the preview SHALL follow

#### Scenario: Other source
- **WHEN** a user chooses "Other source"
- **THEN** the area SHALL be replaced with a different part of the photo

#### Scenario: Keys
- **WHEN** a user presses the keys for the brush size or for deleting while the tool is active
- **THEN** they SHALL change the repair, and not a brush or layer

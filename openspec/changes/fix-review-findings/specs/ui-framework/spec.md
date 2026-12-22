# UI Framework Spec Delta

## MODIFIED Requirements

### Requirement: Module Switcher

The UI SHALL provide a module switcher at the top right with Library, Develop,
Layers, and Export, in that order. The active module SHALL be highlighted with
the accent color. Develop SHALL show adjustments to the whole image, and Layers
those of the selected layer.

#### Scenario: Switch module
- **WHEN** a user selects a module
- **THEN** its tools SHALL be shown and the open image SHALL stay open

#### Scenario: Select a layer
- **WHEN** a user clicks a layer in the stack while another module is active
- **THEN** the Layers module SHALL become active and show that layer's settings

## ADDED Requirements

### Requirement: Panels Stay Available

Panels SHALL not be closable as long as there is no way to open them again.

#### Scenario: Panel tabs
- **WHEN** a user moves panels around
- **THEN** every panel SHALL still be reachable

### Requirement: Shortcuts and Text Input

Shortcuts SHALL be ignored while the user types text, and only then.

#### Scenario: Rename with shortcut characters
- **WHEN** a user presses Delete or types "[" while renaming a layer
- **THEN** only the name SHALL change

#### Scenario: Shortcut after using a slider
- **WHEN** a user changed a slider and then presses a shortcut
- **THEN** the shortcut SHALL work

### Requirement: Settings Persist

The theme, the JPEG quality, and the panel layout SHALL persist across sessions.
Damaged settings SHALL be replaced by defaults and SHALL NOT prevent the start.

#### Scenario: Restart
- **WHEN** a user chooses the light theme and restarts the app
- **THEN** the light theme SHALL be active from the start

# UI Framework Delta

## ADDED Requirements

### Requirement: Resetting the Interface

The settings SHALL have a button that puts the user interface back to how it looked at first: the theme, the text size,
the layout and sizes of the panels, the filmstrip, the histogram, the size of thumbnails, and what the app starts with.

#### Scenario: Ask first
- **WHEN** a user clicks the button
- **THEN** the system SHALL say what changes and what stays, and SHALL only continue if the user confirms it

#### Scenario: Other settings stay
- **WHEN** the interface was reset
- **THEN** photos, edits, saved themes, settings profiles, shortcuts, and all other settings SHALL be the same as before

#### Scenario: No restart
- **WHEN** the interface was reset
- **THEN** it SHALL change right away, and stay so after a restart

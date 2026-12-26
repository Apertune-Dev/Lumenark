# Delta: Presets Spec

## ADDED Requirements

### Requirement: Copy and Paste Adjustments

The system SHALL support copying develop adjustments from one photo and
pasting them onto another photo or a batch of selected photos. Users SHALL
be able to copy all adjustments or select specific categories (white
balance, light, curves, color, sharpening, noise reduction). Pasting SHALL
be a single undoable operation per photo.

#### Scenario: Copy and paste all adjustments
- **WHEN** a user presses Ctrl+C on a photo with edited adjustments
- **THEN** the non-neutral adjustment categories SHALL be copied
- **WHEN** the user opens another photo and presses Ctrl+V
- **THEN** the copied adjustments SHALL be applied to that photo's base
- **THEN** the change SHALL be saved to the catalog

#### Scenario: Partial copy
- **WHEN** a user copies only the Color and Light categories
- **THEN** only those categories SHALL be stored in the clipboard
- **WHEN** the user pastes onto another photo
- **THEN** only color and light SHALL change; other settings SHALL remain

#### Scenario: Batch paste in Library
- **WHEN** a user selects 10 photos in the Library and chooses "Paste
  adjustments"
- **THEN** all 10 photos SHALL receive the copied adjustments
- **THEN** each photo's edit graph SHALL be saved to the catalog

### Requirement: Develop Preset Storage

The system SHALL support saving the current base adjustments as a named
preset, stored persistently as JSON. Presets SHALL capture selected
adjustment categories and their values.

#### Scenario: Save preset
- **WHEN** a user saves the current adjustments as preset "Warm Portrait"
- **THEN** the preset SHALL capture all non-neutral adjustment categories
- **THEN** the preset SHALL persist across application restarts

#### Scenario: Apply preset
- **WHEN** a user applies preset "Warm Portrait" to a photo
- **THEN** only the categories captured in the preset SHALL be modified
- **THEN** the change SHALL be a single undoable operation

#### Scenario: Delete preset
- **WHEN** a user deletes preset "Warm Portrait"
- **THEN** the preset SHALL be removed from persistent storage
- **THEN** photos already edited with it SHALL retain their settings

# Develop Spec Delta

## ADDED Requirements

### Requirement: Spot Removal

The system SHALL replace small areas of a photo with other parts of the same photo. Healing SHALL
use the structure of the other part, with the color and brightness around the area. Cloning SHALL
copy it unchanged. The original file SHALL NOT be modified.

#### Scenario: Remove dust
- **WHEN** a user clicks on a spot in the sky
- **THEN** a fitting part of the photo SHALL be chosen automatically
- **THEN** the spot SHALL disappear, and the gradient of the sky SHALL continue

#### Scenario: Remove a thin line
- **WHEN** a user paints along a line
- **THEN** the whole painted area SHALL be one repair

#### Scenario: No room
- **WHEN** no other part of the photo is large enough
- **THEN** nothing SHALL change, and the user SHALL be told

### Requirement: Repairs before Other Edits

Repairs SHALL be applied before the lens correction and all adjustments and layers.

#### Scenario: Later adjustments
- **WHEN** a user changes the exposure after a repair
- **THEN** the repaired area SHALL change like its surroundings

#### Scenario: Lens correction
- **WHEN** a user changes the lens correction after a repair
- **THEN** the repair SHALL stay on the same part of the photo

#### Scenario: Presets
- **WHEN** a user applies a preset or pastes adjustments
- **THEN** the repairs of the photo SHALL stay as they are

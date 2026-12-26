# Develop Spec Delta

## ADDED Requirements

### Requirement: Everything Sees Repairs

Subject selection, color pickers, and layer thumbnails SHALL use the photo with its repairs.

#### Scenario: Pick a color
- **WHEN** a user picks the white balance or a color on a repaired spot
- **THEN** the color of the repaired photo SHALL be used

### Requirement: Dust Detection

The system SHALL find small dark round spots on smooth areas and repair them. The original file
SHALL NOT be modified.

#### Scenario: Dust in the sky
- **WHEN** a user looks for dust
- **THEN** a repair SHALL be added for each spot that is not repaired yet
- **THEN** all of them SHALL be one step that can be undone

#### Scenario: Texture
- **WHEN** a dark spot is part of a structure, or has another color than its surroundings
- **THEN** it SHOULD NOT be repaired

### Requirement: Copying Repairs

The system SHALL copy repairs to other photos, at the same place of the camera sensor. A fitting
source SHALL be chosen for each photo again.

#### Scenario: Camera held differently
- **WHEN** repairs of a landscape photo are pasted into a portrait photo of the same camera
- **THEN** they SHALL cover the same dust

#### Scenario: Paste again
- **WHEN** a photo already has a repair at that place
- **THEN** it SHALL NOT get another one

#### Scenario: Photo that is not open
- **WHEN** repairs are pasted into photos of the Library
- **THEN** they SHALL be saved as a step in the history of each photo

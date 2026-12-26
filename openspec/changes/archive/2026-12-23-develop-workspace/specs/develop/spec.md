# Develop Spec Delta

## ADDED Requirements

### Requirement: Crop and Straighten

The system SHALL provide a crop tool with handles, aspect ratios, rotation from -45° to 45°,
turning by 90°, and flipping. The result SHALL never contain areas outside of the
photo. Masks SHALL stay on the same part of the photo. The original file SHALL not change.
Perspective correction is specified in "Geometry — Crop, Straighten, Perspective".

#### Scenario: Straighten with a line
- **WHEN** a user draws a line along a tilted horizon with the straighten tool
- **THEN** the photo SHALL be rotated so that the horizon is level
- **THEN** the crop SHALL be reduced as far as needed to leave no empty corners

#### Scenario: Rotate back
- **WHEN** a user rotates a photo and then resets the angle
- **THEN** the crop SHALL have the size that the user chose before

#### Scenario: Keep a ratio
- **WHEN** a user chooses 3 : 2 and drags a corner
- **THEN** the crop SHALL keep this ratio

#### Scenario: Export
- **WHEN** a user exports a cropped photo
- **THEN** the file SHALL contain only the crop, at full resolution

### Requirement: White Balance of Layers

Picking a grey for a layer SHALL set what is missing after the white balance of the background.

#### Scenario: Second light source
- **WHEN** a user picks a grey in the area of a layer
- **THEN** that spot SHALL become neutral if the background and this layer are the only changes

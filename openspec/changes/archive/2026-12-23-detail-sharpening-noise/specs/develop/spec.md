# Develop Spec Delta

## MODIFIED Requirements

### Requirement: Detail — Sharpening and Noise Reduction

The system SHALL provide sharpening with amount, radius, and a threshold that protects smooth
areas, and noise reduction for luminance and color with a setting that keeps detail. Both SHALL
be available for the whole photo and for every layer. Noise SHALL be reduced before the other
adjustments of a layer, and sharpening SHALL come after them.

#### Scenario: High-ISO noise reduction
- **WHEN** a user applies luminance noise reduction to a photo with a high ISO value
- **THEN** noise SHALL be reduced, while the detail setting preserves edges

#### Scenario: Color noise
- **WHEN** a user applies color noise reduction only
- **THEN** colored spots SHALL disappear, and the structure of the brightness SHALL stay

#### Scenario: Sharpening without noise
- **WHEN** a user sharpens a photo with a threshold
- **THEN** edges SHALL get steeper, and areas with less contrast SHALL not change

#### Scenario: Only a part of the photo
- **WHEN** a layer with sharpening or noise reduction has a mask
- **THEN** the photo SHALL change only where the mask allows it

#### Scenario: Zoom
- **WHEN** a photo is shown reduced
- **THEN** the effect SHALL be as strong as in a reduced export
- **WHEN** a photo is shown at 100% or larger
- **THEN** it SHALL show the same details as an export

#### Scenario: Unedited photos
- **WHEN** neither was used
- **THEN** every pixel SHALL stay the same

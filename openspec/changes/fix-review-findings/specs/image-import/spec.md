# Image Import Spec Delta

## ADDED Requirements

### Requirement: Upright Photos

Photos SHALL be shown, edited and exported upright, following the orientation
stored by the camera (EXIF).

#### Scenario: Photo taken with a turned camera
- **WHEN** a user opens a portrait photo that is stored sideways
- **THEN** it SHALL be displayed upright
- **THEN** exports SHALL be upright in every viewer

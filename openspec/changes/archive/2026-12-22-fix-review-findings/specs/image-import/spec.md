# Image Import Spec Delta

## ADDED Requirements

### Requirement: Upright Photos

Photos SHALL be shown, edited and exported upright, following the orientation
stored by the camera (EXIF).

#### Scenario: Photo taken with a turned camera
- **WHEN** a user opens a portrait photo that is stored sideways
- **THEN** it SHALL be displayed upright
- **THEN** exports SHALL be upright in every viewer

### Requirement: Responsive While Opening

Photos SHALL be loaded in the background. The window SHALL stay usable, and the
open photo SHALL stay open until the next one is ready.

#### Scenario: Open another photo while one is loading
- **WHEN** a user opens a second photo before the first one is ready
- **THEN** only the second one SHALL be shown

#### Scenario: Damaged photo
- **WHEN** a photo cannot be decoded
- **THEN** the photo that was open SHALL stay open, and an error SHALL be shown

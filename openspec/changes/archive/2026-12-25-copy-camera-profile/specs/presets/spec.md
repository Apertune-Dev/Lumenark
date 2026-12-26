# Spec Changes: Presets

## ADDED Requirements

### Requirement: Camera Profiles of Several Photos

Copied edits SHALL contain the camera profile of the photo, unless it is the standard one. Users
SHALL be able to choose a camera profile for all selected photos in the Library. Each change SHALL
be one step in the history of the photo.

Only photos that can use a profile SHALL get it. The application SHALL say how many photos cannot
use it, and SHALL still paste all other edits into them.

#### Scenario: Paste a camera profile
- **WHEN** a user copies the edits of a RAW photo with the profile "Flat", and pastes them into
  two RAW photos and a JPEG
- **THEN** both RAW photos SHALL have the profile "Flat"
- **THEN** the JPEG SHALL get the other edits, and the application SHALL say that one photo cannot
  use the camera profile

#### Scenario: Profile for another camera
- **WHEN** a user chooses an imported profile for photos of two cameras
- **THEN** only the photos from the camera of the profile SHALL change

#### Scenario: Photo with the standard profile
- **WHEN** a user copies the edits of a photo with the standard profile
- **THEN** the photos that they are pasted into SHALL keep their profile

#### Scenario: No RAW photo
- **WHEN** no RAW photo is selected
- **THEN** the choice of a camera profile SHALL be disabled, with an explanation

# Image Import Spec Changes

## ADDED Requirements

### Requirement: Import Videos

The system SHALL import videos together with photos from cameras, phones, memory cards, and folders. The
user SHALL be able to leave them out.

#### Scenario: Videos on a camera
- **WHEN** a user imports from a camera or memory card that contains videos
- **THEN** the videos SHALL be offered with the photos, marked with a sign for playing
- **THEN** they SHALL be copied, compared, and added to the library like photos

#### Scenario: Separate folder for videos
- **WHEN** a camera stores videos next to the `DCIM` folder, in `PRIVATE`
- **THEN** these videos SHALL be offered as well, but not their previews and small versions

#### Scenario: Without videos
- **WHEN** the user turns off **Include videos**
- **THEN** only photos SHALL be offered

#### Scenario: Canceling
- **WHEN** the user cancels while a large video is being copied
- **THEN** the import SHALL stop without waiting for the end of this video, and SHALL leave no partial copy

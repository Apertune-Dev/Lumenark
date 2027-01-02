## ADDED Requirements

### Requirement: Tested Cameras

The project SHALL have a public list of the cameras whose RAW photos were tested, with at least one
camera for each RAW format that can be imported. Each photo SHALL be compared with the picture that the camera stored in
its file, in size or shape, orientation, brightness, and color. The list SHALL name known problems.

#### Scenario: Photo like in the camera
- **WHEN** a RAW photo of a tested camera without a known problem is opened
- **THEN** it SHALL have the size or shape that the camera states and be the right way up
- **THEN** its colors SHALL be close to those of the picture that the camera stored
- **THEN** camera, capture time, ISO value, and shutter speed SHALL be read if the file contains them

#### Scenario: New version of the RAW decoder
- **WHEN** the RAW decoder is updated
- **THEN** the check SHALL be repeatable with the same photos

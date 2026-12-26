# Library Spec Changes

## ADDED Requirements

### Requirement: Edit Capture Times

The system SHALL let users correct the capture times of selected photos, without changing their
original files. It SHALL show old and new times before the change.

#### Scenario: Wrong time zone
- **WHEN** a user moves the times of photos by two hours
- **THEN** each photo SHALL be two hours later, and the library SHALL be sorted by the new times

#### Scenario: Two cameras
- **WHEN** a user selects the photos of one camera and enters the exact time of one of them
- **THEN** the others SHALL move by the same amount

#### Scenario: Virtual copies
- **WHEN** the time of a photo changes
- **THEN** its virtual copies SHALL move by the same amount

#### Scenario: Undo
- **WHEN** a user undoes the change
- **THEN** all photos SHALL have their previous times and places

#### Scenario: Export
- **WHEN** a photo with a changed time is exported with its camera data
- **THEN** the EXIF and XMP data of the export SHALL contain the new time

#### Scenario: Impossible date
- **WHEN** a photo has no time, or its new one would be outside of the years 1 to 9999
- **THEN** it SHALL stay as it is, and the user SHALL see that before the change

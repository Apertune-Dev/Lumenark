# Image Import Spec Changes

## ADDED Requirements

### Requirement: HEIC and AVIF Photos

The system SHALL open and import photos in HEIC files (`.heic`, `.heif`, `.hif`) and AVIF files, with
their metadata, color profile, and all bits per channel. The original file SHALL NOT change.

#### Scenario: Photo of an iPhone
- **WHEN** a user imports a HEIC photo that was taken upright
- **THEN** the photo SHALL be upright, with its capture time, camera, and location
- **THEN** its brighter highlights SHALL be visible while HDR is on

#### Scenario: Missing decoder
- **WHEN** the system cannot decode HEIC photos
- **THEN** the import report SHALL say what to install
- **THEN** the photo SHALL NOT be added to the library
- **THEN** AVIF photos SHALL still open

#### Scenario: RAW and HEIC
- **WHEN** a RAW and a HEIC file with the same name are imported from the same folder, and pairs are combined
- **THEN** they SHALL become one photo, like RAW and JPEG

#### Scenario: Photo with light above white
- **WHEN** a photo is stored in HDR10 or HLG
- **THEN** light above white SHALL be kept, and SHALL be recoverable by making the photo darker

### Requirement: Processed RAW Photos

The system SHALL open DNG files that contain finished colors for each pixel, such as Apple ProRAW, also
if they are compressed with JPEG XL.

#### Scenario: New ProRAW photo
- **WHEN** a user imports a ProRAW photo
- **THEN** it SHALL be developed from its full data, not from its preview
- **THEN** it SHALL start without sharpening and noise reduction, because the phone already did both

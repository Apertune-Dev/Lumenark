## MODIFIED Requirements

### Requirement: HEIC and AVIF Photos

The system SHALL open and import photos in HEIC files (`.heic`, `.heif`, `.hif`) and AVIF files, with
their metadata, color profile, and all bits per channel. The original file SHALL NOT change.
HEIC SHALL use its existing system provider. AVIF pixels SHALL use dynamically loaded libheif
with an AV1 decoder, while Lumenark SHALL retain container, metadata, orientation, color,
alpha, grid, and gain-map handling. Processing time SHALL grow linearly with the number of
properties, not quadratically.

#### Scenario: Photo of an iPhone
- **WHEN** a user imports a HEIC photo that was taken upright
- **THEN** the photo SHALL be upright, with its capture time, camera, and location
- **THEN** its brighter highlights SHALL be visible while HDR is on

#### Scenario: Missing decoder
- **WHEN** the system cannot decode HEIC or AVIF photos
- **THEN** the import report SHALL say what to install for the affected format
- **THEN** the affected photo SHALL NOT be added to the library
- **THEN** formats with an available provider SHALL still open

#### Scenario: RAW and HEIC
- **WHEN** a RAW and a HEIC file with the same name are imported from the same folder, and pairs are combined
- **THEN** they SHALL become one photo, like RAW and JPEG

#### Scenario: Photo with light above white
- **WHEN** a photo is stored in HDR10 or HLG
- **THEN** light above white SHALL be kept, and SHALL be recoverable by making the photo darker

#### Scenario: Many duplicate properties
- **WHEN** a HEIF file contains many items that share many duplicate properties
- **THEN** processing SHALL complete in time linear in the number of property references
- **THEN** no quadratic scan SHALL occur during property deduplication

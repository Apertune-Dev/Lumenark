## ADDED Requirements

### Requirement: Capture Time Export Preservation

When capture metadata is included, export SHALL write the effective local capture time and its
known numeric offset without inventing zone information. Lumenark XMP output SHALL preserve
additional details needed for a lossless Lumenark round-trip.

#### Scenario: Known offset
- **WHEN** a photo with an effective local time and numeric offset is exported with capture metadata
- **THEN** existing supported EXIF offset fields and XMP fields SHALL contain that same local reading and offset
- **THEN** the instant represented by the export SHALL match the catalog value

#### Scenario: Missing EXIF offset field
- **WHEN** the source EXIF has no offset field to replace safely in place
- **THEN** the export SHALL NOT move manufacturer-note data to add one
- **THEN** XMP SHALL still contain the numeric offset and Lumenark details

#### Scenario: Unknown offset
- **WHEN** a photo with an unknown offset is exported
- **THEN** the export SHALL leave the offset unknown or omit it as the format permits
- **THEN** it SHALL NOT write UTC or the host machine's offset as a substitute

#### Scenario: Lumenark details round-trip
- **WHEN** a Lumenark XMP sidecar or export contains zone, provenance, or original-value details
- **THEN** a versioned Lumenark extension SHALL preserve those details alongside standard date fields
- **THEN** stale or malformed extension details SHALL NOT override a disagreeing standard date

#### Scenario: Edited value
- **WHEN** a user moves, aligns, or changes the offset of a capture time and exports the photo
- **THEN** the export SHALL contain the edited effective value
- **THEN** the original file SHALL remain byte-identical

#### Scenario: Estimated value
- **WHEN** an estimated or file-modification value, including a user-edited offset, is exported
- **THEN** XMP SHALL carry the value, details, and an explicit estimated flag
- **THEN** EXIF capture-date fields SHALL NOT present the value as camera-known
- **THEN** reimport SHALL preserve the estimated state

#### Scenario: DNG copy
- **WHEN** a DNG export is a copy of the original
- **THEN** its capture metadata and content SHALL remain byte-identical to the source

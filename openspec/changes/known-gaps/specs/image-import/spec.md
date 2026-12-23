# Delta: Image Import

## MODIFIED Requirements

### Requirement: Supported Input Formats

The system SHALL support importing the following formats:

- **RAW:** CR2/CR3 (Canon), NEF/NRW (Nikon), ARW (Sony), SRW (Samsung), RAF
  (Fujifilm), DNG (Adobe), ORF (Olympus), RW2 (Panasonic), PEF (Pentax)
- **Raster:** JPEG, TIFF (8/16-bit), PNG, WebP, HEIF/HEIC, PSD (flattened)

RAW files SHALL be developed with the white balance that the camera chose.

#### Scenario: Import RAW file
- **WHEN** a user imports a .CR3 file
- **THEN** the RAW data SHALL be decoded and a preview generated
- **THEN** EXIF metadata SHALL be extracted and stored in the catalog

#### Scenario: Unknown compression
- **WHEN** the sensor data of a RAW file cannot be decoded, but it contains a preview in
  full size
- **THEN** the preview SHALL be used

#### Scenario: Damaged RAW file
- **WHEN** a RAW file is damaged
- **THEN** it SHALL be listed as failed, and the import SHALL continue

#### Scenario: Import unsupported format
- **WHEN** a user attempts to import an unsupported file type
- **THEN** the file SHALL be skipped with a clear warning in the import report

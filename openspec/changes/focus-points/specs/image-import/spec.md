## MODIFIED Requirements

### Requirement: AF Point Metadata Extraction

The system SHALL extract camera autofocus point data from EXIF/maker notes during import and store it in
the catalog for later display.

#### Scenario: Extract AF point data
- **WHEN** an image with AF point data is imported
- **THEN** the AF point position(s), selected AF area mode, and focus distance SHALL be extracted and
  stored in the catalog as far as the camera recorded them
- **THEN** the data SHALL be available for the AF point overlay

#### Scenario: Manufacturer-specific AF data
- **WHEN** importing files from Canon, Nikon, Sony, Fujifilm, or other supported manufacturers
- **THEN** manufacturer-specific AF point data (from maker notes) SHALL be parsed where possible
- **THEN** unparseable or unknown AF data SHALL be silently skipped without failing the import

#### Scenario: No AF data in file
- **WHEN** an image has no AF point metadata (e.g. manual focus, scanned film)
- **THEN** the import SHALL succeed normally
- **THEN** the catalog entry SHALL record that no AF data is available

#### Scenario: Photos of earlier versions
- **WHEN** a photo is opened that was imported before AF data was stored
- **THEN** its AF data SHALL be extracted and stored

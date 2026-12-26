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

### Requirement: Import from Camera

The system SHALL import images from cameras, phones, and memory cards. Cameras and phones
SHALL be accessed directly via USB with PTP or MTP. Memory cards, and cameras that
appear as a drive, SHALL be recognized by their `DCIM` folder.

The files SHALL always be transferred to a folder on disk that the user gives for the
import. A catalog entry SHALL NOT refer to a file on a camera or memory card.

#### Scenario: Camera detected
- **WHEN** a camera is connected via USB
- **THEN** the camera SHALL appear in the import dialog with its model name
- **THEN** the user SHALL be able to browse thumbnails on the camera

#### Scenario: Camera connected later
- **WHEN** a camera is connected while the import dialog is open
- **THEN** the user SHALL be able to search again

#### Scenario: Import from camera
- **WHEN** a user imports images from a camera or memory card
- **THEN** the user SHALL give the path of the destination folder before the import
  starts. The last or default one SHALL be suggested
- **THEN** the files SHALL be transferred to this folder and added to the catalog
- **THEN** the transfer SHALL run in a background job with progress reporting

#### Scenario: Remove photos from the camera
- **WHEN** the user has chosen to remove photos from the camera after the transfer
- **THEN** each file SHALL be removed only after its copy was compared with it
  successfully
- **THEN** files that were not imported SHALL stay on the camera

#### Scenario: Camera is disconnected
- **WHEN** the connection is lost during an import
- **THEN** the import SHALL stop and report how many photos are missing
- **THEN** photos that were imported already SHALL stay in the library

#### Scenario: Camera cannot be used
- **WHEN** another program uses the camera, or it is locked
- **THEN** the user SHALL be told what to do

# Image Import Spec

Importing images from disk, folders, cameras, and watch folders into the
Lumenark catalog.

## Requirements

### Requirement: Import from Disk

The system SHALL import images from individual files, folders (non-recursive),
and folder trees (recursive) into the catalog.

#### Scenario: Import single file
- **WHEN** a user selects one or more image files and chooses Import
- **THEN** each file SHALL be added to the catalog with metadata extracted
- **THEN** a thumbnail SHALL be generated and cached

#### Scenario: Import folder tree
- **WHEN** a user imports a folder with recursion enabled
- **THEN** all supported image files in the tree SHALL be imported
- **THEN** the folder structure SHALL be preserved as catalog folders

### Requirement: Supported Input Formats

The system SHALL support importing the following formats:

- **RAW:** CR2/CR3 (Canon), NEF/NRW (Nikon), ARW/SRW (Sony), RAF (Fujifilm),
  DNG (Adobe), ORF (Olympus), RW2 (Panasonic), PEF (Pentax), and others
  supported by `rawloader` / LibRaw
- **Raster:** JPEG, TIFF (8/16-bit), PNG, WebP, HEIF/HEIC, PSD (flattened), DNG

#### Scenario: Import RAW file
- **WHEN** a user imports a .CR3 file
- **THEN** the RAW data SHALL be decoded and a preview generated
- **THEN** EXIF metadata SHALL be extracted and stored in the catalog

#### Scenario: Import unsupported format
- **WHEN** a user attempts to import an unsupported file type
- **THEN** the file SHALL be skipped with a clear warning in the import report

### Requirement: Import from Camera

The system SHALL import images directly from connected cameras via USB/PTP
using libgphoto2.

#### Scenario: Camera detected
- **WHEN** a camera is connected via USB
- **THEN** the camera SHALL appear in the import dialog with its model name
- **THEN** the user SHALL be able to browse thumbnails on the camera

#### Scenario: Import from camera
- **WHEN** a user selects images on a connected camera and imports
- **THEN** the files SHALL be transferred to a user-specified destination folder
- **THEN** the files SHALL be added to the catalog
- **THEN** the transfer SHALL run in a background job with progress reporting

### Requirement: Watch Folder (Auto-Import)

The system SHALL monitor user-configured watch folders and automatically
import new images as they appear.

#### Scenario: New file in watch folder
- **WHEN** a new supported image file appears in a watch folder
- **THEN** it SHALL be automatically imported into the catalog within 5 seconds
- **THEN** the user SHALL see a non-blocking notification

### Requirement: Import Presets

The system SHALL support import presets that apply metadata templates,
keywords, and initial develop settings during import.

#### Scenario: Apply preset on import
- **WHEN** a user imports with a preset that adds keyword "client-X" and
  applies develop preset "Portrait Base"
- **THEN** all imported images SHALL receive the keyword and the develop settings

### Requirement: Duplicate Detection on Import

The system SHALL detect duplicate images during import using BLAKE3 content
hashing and SHALL give the user options for handling duplicates.

#### Scenario: Duplicate detected
- **WHEN** an imported file's hash matches an existing catalog entry
- **THEN** the user SHALL be shown options: skip, import as variant, or replace

### Requirement: Background Import Queue

All import operations SHALL run as background jobs with progress reporting,
cancellation support, and persistence across application restarts.

#### Scenario: Cancel import
- **WHEN** a user cancels an in-progress import of 500 files
- **THEN** the import SHALL stop within 2 seconds
- **THEN** already-imported files SHALL remain in the catalog
- **THEN** the job SHALL be marked as cancelled in the job history

#### Scenario: Resume after restart
- **WHEN** the application restarts during a large import
- **THEN** the import queue SHALL persist and offer to resume on next launch

### Requirement: Non-Destructive Guarantee

Import SHALL NEVER modify, move, or delete original image files. Files SHALL
be referenced in-place or copied to a user-specified destination only with
explicit user consent.

#### Scenario: In-place import
- **WHEN** a user imports files without choosing "copy to destination"
- **THEN** the original files SHALL remain untouched at their original paths
- **THEN** the catalog SHALL reference the original paths

### Requirement: Default Import Destination in Settings

The application settings SHALL include a configurable default import
destination folder and import mode. These settings SHALL apply to all
import sources (disk, camera, watch folder) unless overridden per-import.

#### Scenario: Configure default destination
- **WHEN** a user sets a default import destination folder in settings
- **THEN** all subsequent imports SHALL copy files to that folder by default
- **THEN** the import dialog SHALL show the destination with an option to
  change it for that import only

#### Scenario: Import mode — reference vs. copy
- **WHEN** the import mode is set to "reference" (default)
- **THEN** files SHALL be cataloged in-place without copying
- **THEN** the original files SHALL NOT be modified

#### Scenario: Import mode — copy
- **WHEN** the import mode is set to "copy"
- **THEN** files SHALL be copied to the destination folder before cataloging
- **THEN** the catalog SHALL reference the copied files
- **THEN** the original files SHALL remain untouched

#### Scenario: Organize by date
- **WHEN** "organize by date" is enabled in import settings
- **THEN** copied files SHALL be placed in a `YYYY/MM/DD` subfolder hierarchy
  under the destination
- **THEN** the date SHALL be derived from EXIF capture time

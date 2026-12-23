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
- **THEN** a thumbnail SHALL be generated in the background and cached, at the latest
  when the photo is shown

#### Scenario: Import folder tree
- **WHEN** a user imports a folder with recursion enabled
- **THEN** all supported image files in the tree SHALL be imported
- **THEN** the user SHALL be able to recreate the folder structure as virtual folders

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

The system SHALL import images from cameras and memory cards. Cameras SHALL be
accessed directly via USB/PTP using libgphoto2. Memory cards, and cameras that appear
as a drive, SHALL be recognized by their `DCIM` folder.

The files SHALL always be transferred to a folder on disk that the user gives for the
import. A catalog entry SHALL NOT refer to a file on a camera or memory card.

#### Scenario: Camera detected
- **WHEN** a camera is connected via USB
- **THEN** the camera SHALL appear in the import dialog with its model name
- **THEN** the user SHALL be able to browse thumbnails on the camera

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

Import SHALL NEVER modify the content of image files. Files SHALL be referenced
in-place or transferred to a destination folder that the user has given. A transfer
SHALL leave the source file in place, unless the user has explicitly chosen
to remove it after its copy was verified.

#### Scenario: In-place import
- **WHEN** a user imports files without choosing a destination folder
- **THEN** the original files SHALL remain untouched at their original paths
- **THEN** the catalog SHALL reference the original paths

#### Scenario: Copy is damaged
- **WHEN** the content of a copy differs from its source
- **THEN** the copy SHALL be deleted and the source SHALL be kept
- **THEN** the import report SHALL list the file as failed

#### Scenario: File name is taken
- **WHEN** another file with the same name exists in the destination folder
- **THEN** the existing file SHALL NOT be changed
- **THEN** the imported file SHALL get a number after its name

### Requirement: Import Mode and Destination

Each import SHALL either leave files where they are ("reference") or copy them to a
destination folder ("copy"). The mode alone SHALL decide this. The
application SHALL remember the last mode and destination and suggest them for the next
import. Imports from a camera or memory card SHALL always use "copy".

#### Scenario: Import mode — reference
- **WHEN** the import mode is "reference" (default for files on disk)
- **THEN** files SHALL be cataloged in-place without copying

#### Scenario: Import mode — copy
- **WHEN** the import mode is "copy"
- **THEN** files SHALL be copied to the destination folder before cataloging
- **THEN** the catalog SHALL reference the copied files

#### Scenario: Organize by date
- **WHEN** "organize by date" is enabled for a copy
- **THEN** copied files SHALL be placed in a `YYYY/MM/DD` subfolder hierarchy
  under the destination
- **THEN** the date SHALL be derived from EXIF capture time, or from the modification
  time of the file if there is none

### Requirement: Virtual Folders on Import

An import SHALL be able to add its photos to a virtual folder, and to recreate the
folder structure of the source as virtual folders in it.

#### Scenario: Import into a virtual folder
- **WHEN** a user imports photos into the virtual folder "Italy"
- **THEN** all of them SHALL be in "Italy", wherever their files are stored
- **THEN** photos that were in the library already SHALL be added to it as well

### Requirement: AF Point Metadata Extraction

The system SHALL extract camera autofocus point data from EXIF/maker notes
during import and store it in the catalog for later display.

#### Scenario: Extract AF point data
- **WHEN** an image with AF point EXIF data is imported
- **THEN** the AF point position(s), selected AF area mode, and focus distance
  SHALL be extracted and stored in the catalog
- **THEN** the data SHALL be available for the AF point overlay in the
  develop module

#### Scenario: Manufacturer-specific AF data
- **WHEN** importing RAW files from Canon, Nikon, Sony, Fujifilm, or other
  supported manufacturers
- **THEN** manufacturer-specific AF point data (from maker notes) SHALL be
  parsed where possible
- **THEN** unparseable or unknown AF data SHALL be silently skipped without
  failing the import

#### Scenario: No AF data in file
- **WHEN** an image has no AF point metadata (e.g. manual focus, scanned
  film, smartphone photo)
- **THEN** the import SHALL succeed normally
- **THEN** the catalog entry SHALL record that no AF data is available

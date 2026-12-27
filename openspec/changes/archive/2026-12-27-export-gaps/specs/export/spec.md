# Export Spec Delta

## MODIFIED Requirements

### Requirement: Export Formats

The system SHALL support exporting to: JPEG, TIFF (8/16-bit), PNG, WebP, AVIF,
DNG, and the original RAW format (copy). JPEG SHALL support quality 1–100 and
progressive encoding. WebP SHALL support lossy quality 1–100 and lossless mode.
DNG export SHALL copy the original RAW file when the source is a RAW format.

#### Scenario: Export WebP
- **WHEN** a user exports an image as WebP at quality 80
- **THEN** the edit graph SHALL be rendered at full resolution
- **THEN** the output SHALL be encoded as a lossy WebP file

#### Scenario: Export lossless WebP
- **WHEN** a user exports an image as WebP and turns on "Lossless"
- **THEN** the file SHALL contain every pixel as it was rendered, no matter the quality

#### Scenario: Export DNG from RAW source
- **WHEN** a user exports a RAW photo as DNG
- **THEN** the original RAW file SHALL be copied to the destination with a .dng extension
- **THEN** the file content SHALL be identical to the original

#### Scenario: Export DNG from non-RAW source
- **WHEN** a user exports a JPEG photo as DNG
- **THEN** the export SHALL fail with an error explaining that DNG requires a RAW source

#### Scenario: Export JPEG
- **WHEN** a user exports an image as JPEG at quality 90
- **THEN** the edit graph SHALL be rendered at full resolution
- **THEN** the output SHALL be encoded as a baseline or progressive JPEG

#### Scenario: Export 16-bit TIFF
- **WHEN** a user exports as 16-bit TIFF
- **THEN** the full dynamic range of the edit SHALL be preserved

### Requirement: Export Destination

The system SHALL support exporting to: a chosen folder, a subfolder hierarchy
mirroring the catalog structure, or the same folder as the original.

#### Scenario: Chosen folder
- **WHEN** a user chooses a folder and starts the export
- **THEN** all exported files SHALL be written to this folder

#### Scenario: Structure of the catalog
- **WHEN** a user exports photos of several virtual folders and chooses to keep the structure
- **THEN** each file SHALL be written to a subfolder named like the virtual folder of its photo

#### Scenario: Folder of the original
- **WHEN** a user exports photos to the folders of their originals
- **THEN** each file SHALL be written next to its original
- **THEN** no original SHALL be overwritten

#### Scenario: Photo in several virtual folders
- **WHEN** a photo is in several virtual folders and the user keeps the structure
- **THEN** it SHALL be exported once, into the folder that the user exports from if it is in there

#### Scenario: Files next to originals
- **WHEN** a file with the name of the export exists in the folder of an original
- **THEN** it SHALL NOT be replaced, even if it is not in the catalog

### Requirement: Non-Destructive Export

Export SHALL NEVER overwrite original files. If an export path collides with
an existing file, the user SHALL be prompted to rename, skip, or overwrite
(the overwrite SHALL only ever target previously exported files, never
originals tracked in the catalog). An original SHALL be recognized by the file
itself, also if the export path is a link to it. Both files of a RAW and JPEG pair
are originals.

#### Scenario: Collision with original
- **WHEN** an export path would overwrite an original image tracked in the catalog
- **THEN** the export SHALL be blocked with an error message

#### Scenario: Link to an original
- **WHEN** an export path is a hard link or symbolic link to an original image
- **THEN** the export SHALL be blocked with an error message

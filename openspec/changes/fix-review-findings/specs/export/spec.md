# Export Spec Delta

## ADDED Requirements

### Requirement: Complete Exports Only

An export SHALL replace an existing file only once the new file is complete.

#### Scenario: Export fails
- **WHEN** exporting over a previous export fails, for example because the disk is full
- **THEN** the previous export SHALL still be there, unchanged

### Requirement: Metadata Is Kept

Until users can choose metadata, exports SHALL contain the EXIF data and the RGB
color profile of the original. The orientation SHALL match the exported pixels,
and an embedded preview of the unedited photo SHALL NOT be shown by viewers.

#### Scenario: Photo with a wide color profile
- **WHEN** a user exports a photo that has an Adobe RGB profile
- **THEN** the export SHALL have the same profile

### Requirement: Responsive While Exporting

Exports SHALL run in the background with the edits at the time of the export.
Closing the app SHALL not cut off a running export.

#### Scenario: Edit during an export
- **WHEN** a user changes the photo while it is being exported
- **THEN** the export SHALL not contain that change

## MODIFIED Requirements

### Requirement: Non-Destructive Export

Export SHALL NEVER overwrite original files. If an export path collides with
an existing file, the user SHALL be prompted to rename, skip, or overwrite
(the overwrite SHALL only ever target previously exported files, never
originals tracked in the catalog). An original SHALL be recognized by the file
itself, also if the export path is a link to it.

#### Scenario: Collision with original
- **WHEN** an export path would overwrite an original image tracked in the catalog
- **THEN** the export SHALL be blocked with an error message

#### Scenario: Link to an original
- **WHEN** an export path is a hard link or symbolic link to an original image
- **THEN** the export SHALL be blocked with an error message

# Library Spec Changes

These requirements add to those in [hybrid-xmp](../../../2026-12-24-hybrid-xmp/specs/library/spec.md).

## ADDED Requirements

### Requirement: Sidecars of Other Applications

Writing a sidecar SHALL NOT change or remove any content that Lumenark does not manage. The system
SHALL find sidecars named after the whole file name and after the name without its extension.

#### Scenario: Existing sidecar of Lightroom
- **WHEN** Lumenark writes the rating of a photo that has a sidecar from Lightroom
- **THEN** the rating SHALL change in that file
- **THEN** the develop settings and all other properties in it SHALL stay the same

#### Scenario: Damaged sidecar
- **WHEN** a sidecar cannot be read
- **THEN** the system SHALL NOT change it
- **THEN** the system SHALL tell the user which file it is

#### Scenario: Sidecar that was never read
- **WHEN** a photo in the library has a sidecar that Lumenark never read, with metadata that is not
  in the catalog
- **THEN** the system SHALL NOT overwrite it until the user re-imports it or agrees to overwrite it

### Requirement: Sidecars Follow Their Photos

The system SHALL copy sidecars together with the photos of an import, and SHALL NOT overwrite
existing files.

#### Scenario: Move photos from a memory card
- **WHEN** a user moves photos with sidecars to a folder
- **THEN** the sidecars SHALL be in that folder with the names of the photos
- **THEN** each source SHALL be deleted only after it was copied completely

### Requirement: Reliable Sidecar Writing

Every change to a rating, label, flag, keyword, or edit SHALL reach the sidecar if writing is on,
even if the app ends before that. Writing SHALL NOT block the window.

#### Scenario: The drive is not connected
- **WHEN** a photo changes while its drive is not connected
- **THEN** the system SHALL write its sidecar later, when the user tries again or starts the app

### Requirement: Save Sidecars on Request

The user SHALL be able to save the edits and metadata of selected photos to their sidecars, even if
writing after changes is off.

#### Scenario: Save edits while writing is off
- **WHEN** a user edits a photo and saves its sidecar from the menu of the photo
- **THEN** the sidecar SHALL contain the edits, rating, keywords, and texts of the catalog
- **AND** sidecars of other photos SHALL NOT change

#### Scenario: The sidecar was never read
- **WHEN** a user saves the sidecar of a photo, and the file contains metadata that is not in the
  catalog
- **THEN** the system SHALL ask before overwriting it

### Requirement: Sources of Metadata

The system SHALL use the sidecar of a photo before XMP inside of the photo, and XMP before EXIF
data. The system SHALL NOT combine ratings, labels, flags, keywords, or edits of several sources.

#### Scenario: Sidecar and embedded XMP
- **WHEN** a photo has a sidecar with a rating, and XMP inside with another rating and a title
- **THEN** the catalog SHALL contain the rating of the sidecar and the title of the photo

#### Scenario: Import an export with edits
- **WHEN** a user imports a photo that Lumenark exported together with its edits
- **THEN** the edits SHALL NOT be applied again

#### Scenario: First entry was removed
- **WHEN** a user re-imports the sidecar for a virtual copy whose first entry was removed
- **THEN** the copy SHALL keep its own edits

# Library Spec Changes

These requirements make "Metadata Viewing and Editing" of the
[library spec](../../../../../specs/library/spec.md) more specific.

## ADDED Requirements

### Requirement: Editing Descriptions

The system SHALL let users change and remove the title, caption, creator, copyright, and location
of all selected photos at once. Original files SHALL NOT change.

#### Scenario: Photos with different values
- **WHEN** the selected photos have different titles
- **THEN** the title field SHALL say so
- **THEN** no title SHALL change unless the user types a new one or removes them

#### Scenario: Replace texts of several photos
- **WHEN** a user changes a value that several of the selected photos have already
- **THEN** the system SHALL ask before it replaces them

#### Scenario: Text that is not a location
- **WHEN** a user types a location that the system does not understand
- **THEN** the system SHALL say what it expects, and the location SHALL stay the same

### Requirement: Removed Descriptions Stay Removed

The system SHALL NOT include removed values in sidecars and exports, and SHALL NOT read them from
the photo again.

#### Scenario: Remove a location before sharing
- **WHEN** a user removes the location of a photo whose original contains one, and exports it
- **THEN** the exported file SHALL NOT contain a location in XMP or EXIF

#### Scenario: DNG copies
- **WHEN** a user exports the original RAW file as DNG
- **THEN** the copy SHALL still contain everything that the original contains

### Requirement: Creator and Copyright of New Photos

The system SHALL add a creator and a copyright from the settings to imported photos that have none,
and to selected photos on request.

#### Scenario: Import with a copyright
- **WHEN** a user imports a photo from 2024 with the copyright "© {year} Ana"
- **THEN** its copyright SHALL be "© 2024 Ana"
- **THEN** a photo that has a copyright already SHALL keep it

### Requirement: Descriptions of Older Libraries

The system SHALL read descriptions of photos that were added by versions without them, without
blocking the window and without changing anything that the user entered.

### Requirement: Search in Descriptions

The search of the Library and rules of smart folders SHALL find words in titles, captions, creators,
and copyright, in addition to file names and keywords.

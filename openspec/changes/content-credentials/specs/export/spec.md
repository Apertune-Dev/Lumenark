# Delta: Export

## ADDED Requirements

### Requirement: Credentials Lost in Exports

Before an export starts, the application SHALL say how many of its photos have Content Credentials that the exported files
will not contain.

#### Scenario: Export without signing
- **WHEN** a user exports three photos as JPEG without signing, and one has credentials
- **THEN** the Export tab SHALL say that the credentials of one photo are not kept
- **AND** the report after the export SHALL say so again

#### Scenario: Copy as DNG
- **WHEN** a RAW photo is exported as DNG
- **THEN** the file SHALL be an unchanged copy with its credentials, and there SHALL NOT be a hint

### Requirement: Sign Exports

Users SHALL be able to sign exports as JPEG, PNG, TIFF, WebP, and AVIF with their own certificate. This SHALL be off by default,
and a part of export presets. The credentials SHALL contain the application, the kinds of edits in the export, and whether AI
was used. They SHALL NOT contain values of edits, names of files and folders, or metadata that the user left out. If the origin of
a photo is not known, the credentials SHALL NOT claim one.

#### Scenario: Edited photo
- **WHEN** a user signs the export of a photo with changed colors, a crop, and AI noise removal
- **THEN** the credentials SHALL contain these three kinds of edits, and that AI was used

#### Scenario: Original without credentials
- **WHEN** the original has no credentials
- **THEN** the credentials SHALL say that a photo was opened, and SHALL NOT say that a camera made it

#### Scenario: Original with credentials
- **WHEN** the original has credentials, and the user exports all metadata
- **THEN** the signed file SHALL contain them as well

#### Scenario: Metadata is left out
- **WHEN** the original has credentials, and the user leaves out the location or other metadata
- **THEN** the signed file SHALL NOT contain the credentials of the original
- **AND** the application SHALL have said so before

#### Scenario: Signing fails
- **WHEN** a photo cannot be signed
- **THEN** it SHALL be reported as failed with the reason
- **AND** no file without a signature SHALL be written, and an existing one SHALL stay unchanged

#### Scenario: Format that cannot be signed
- **WHEN** the user turns on signing for a kind of file that cannot be signed
- **THEN** the application SHALL say so before the export starts

### Requirement: Sign Published Photos

Signing photos of a gallery SHALL be a separate choice. It SHALL be off for each new gallery, and the application SHALL say that
visitors can see the name in the certificate.

#### Scenario: New gallery
- **WHEN** a user who signs exports creates a gallery
- **THEN** its photos SHALL NOT be signed, unless the user turns it on there

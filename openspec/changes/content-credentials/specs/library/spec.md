# Delta: Library

## ADDED Requirements

### Requirement: Content Credentials of a Photo

The application SHALL show the Content Credentials (C2PA) that a photo contains, if its format is supported: the signer, the
time, the device or program, the edits, the use of AI, and earlier versions. It SHALL say whether the signature fits the file, and
whether the signer is on the trust list. It SHALL NOT claim that the content of a photo is true. Reading credentials
SHALL NOT make imports slower, and SHALL NOT change the photo.

#### Scenario: Known signer
- **WHEN** the signature fits the file, and the signer is on the trust list
- **THEN** the name of the signer SHALL be shown

#### Scenario: Unknown signer
- **WHEN** the signature fits the file, but the signer is not on the trust list
- **THEN** the application SHALL say that the signer is unknown
- **AND** it SHALL NOT show the name as if it was confirmed

#### Scenario: Changed file
- **WHEN** a photo was changed after it was signed
- **THEN** the application SHALL say so

#### Scenario: Changed original
- **WHEN** the signature of a photo fits, but that of an earlier version in it does not
- **THEN** the application SHALL say this for the earlier version

#### Scenario: No credentials
- **WHEN** a photo has no credentials
- **THEN** there SHALL NOT be a warning

#### Scenario: Damaged credentials
- **WHEN** credentials are damaged or too large
- **THEN** the application SHALL say that they cannot be read, and the photo SHALL still be usable

#### Scenario: Age of the trust list
- **WHEN** the user opens the details of the credentials
- **THEN** the date of the trust list that is used SHALL be shown

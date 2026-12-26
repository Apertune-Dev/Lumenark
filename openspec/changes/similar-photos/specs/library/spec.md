# Spec Delta: Library

## MODIFIED Requirements

### Requirement: Duplicate Photo Detection

The system SHALL detect visually similar or identical photos in the catalog
using perceptual hashing, beyond exact file duplicates. Perceptual hashes SHALL
only suggest photos. The system SHALL NOT delete, replace, or skip a photo
because of its perceptual hash without a decision of the user.

#### Scenario: Find similar images
- **WHEN** a user runs "find duplicates" on a folder
- **THEN** groups of visually similar images SHALL be presented for review

#### Scenario: Changed versions of a photo
- **WHEN** a photo was compressed again, made smaller, turned by 90 degrees,
  mirrored, or changed in brightness
- **THEN** it SHALL be similar to the original

#### Scenario: Other metadata
- **WHEN** two files only differ in their metadata
- **THEN** their perceptual hashes SHALL be the same

#### Scenario: Photo without content
- **WHEN** a photo shows nearly nothing, like a black frame or a clear sky
- **THEN** it SHALL NOT be similar to any photo

#### Scenario: Another version of the algorithm
- **WHEN** a stored hash was calculated by another version of the algorithm
- **THEN** it SHALL NOT be compared, and SHALL be calculated again

#### Scenario: Hashes are calculated once
- **WHEN** a photo has virtual copies, or several files have the same content
- **THEN** the hash SHALL be calculated once for all of them
- **THEN** it SHALL be calculated again after the photo got another file

#### Scenario: Cancel the calculation
- **WHEN** the user cancels while hashes are calculated
- **THEN** the finished ones SHALL stay in the catalog
- **THEN** the next search SHALL only calculate the others

#### Scenario: Series of similar photos
- **WHEN** each photo of a series is similar to the next one, but the first one
  is not similar to the last one
- **THEN** each group SHALL have a photo that is similar to all others in it

#### Scenario: Files that cannot be compared
- **WHEN** a file is missing, damaged, or was changed by another program
- **THEN** the search SHALL continue with the other photos
- **THEN** the file SHALL be reported, and tried again by the next search

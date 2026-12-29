# Delta: Library

## MODIFIED Requirements

### Requirement: Duplicate Photo Detection

The system SHALL detect visually similar or identical photos in the catalog
using perceptual hashing, beyond exact file duplicates. Perceptual hashes SHALL
only suggest photos. The system SHALL NOT delete, replace, or skip a photo
because of its perceptual hash without a decision of the user.

#### Scenario: Go through similar photos of the library
- **WHEN** the user decides about a photo of a group
- **THEN** the next photo without a decision SHALL be shown, and then the next group
- **THEN** a photo that the user calls better SHALL stay instead of the previous one, and the user
  SHALL be asked about the previous one again
- **THEN** removing or keeping the rest of a group SHALL NOT change earlier decisions
- **THEN** the user SHALL be able to take back each decision until the decisions are applied
- **THEN** no photo SHALL be removed or replaced before the user confirmed it

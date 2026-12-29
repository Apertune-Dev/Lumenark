# Delta: Library

## MODIFIED Requirements

### Requirement: Duplicate Photo Detection

The system SHALL detect visually similar or identical photos in the catalog
using perceptual hashing, beyond exact file duplicates. Perceptual hashes SHALL
only suggest photos. The system SHALL NOT delete, replace, or skip a photo
because of its perceptual hash without a decision of the user.

#### Scenario: Sharpest similar photos of the library
- **WHEN** a photo of a group in the library is clearly less sharp than others
- **THEN** the sharpest photos SHALL be marked during the review
- **THEN** one of them SHALL be the one that stays when the user gets to the group, unless the
  sharpness is not known until then or the user decided about the group already
- **THEN** the photo that stays SHALL NOT change by itself while the group is shown
- **THEN** the system SHALL NOT remove a photo because of its sharpness
- **THEN** comparing the sharpness SHALL NOT delay the search noticeably or block the review

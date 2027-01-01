## MODIFIED Requirements

### Requirement: Duplicate Photo Detection

The system SHALL detect visually similar or identical photos in the catalog
using perceptual hashing, beyond exact file duplicates. Perceptual hashes SHALL
only suggest photos. The system SHALL NOT delete, replace, or skip a photo
because of its perceptual hash without a decision of the user.

#### Scenario: Find similar images
- **WHEN** a user runs "Find similar photos" on a folder or on filtered photos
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

#### Scenario: Decide about similar photos of the library
- **WHEN** the user looks at a group
- **THEN** each photo SHALL be shown next to the one that stays
- **THEN** the user SHALL be able to remove it, to use its file for the photo
  that stays, or to keep both
- **THEN** both SHALL be kept without a decision

#### Scenario: Go through similar photos of the library
- **WHEN** the user decides about a photo of a group
- **THEN** the next photo without a decision SHALL be shown, and then the next group
- **THEN** a photo that the user calls better SHALL stay instead of the previous one, and the user
  SHALL be asked about the previous one again
- **THEN** removing or keeping the rest of a group SHALL NOT change earlier decisions
- **THEN** the user SHALL be able to take back each decision until the decisions are applied
- **THEN** no photo SHALL be removed or replaced before the user confirmed it

#### Scenario: Sharpest similar photos of the library
- **WHEN** a photo of a group in the library is clearly less sharp than others
- **THEN** the sharpest photos SHALL be marked during the review
- **THEN** one of them SHALL be the one that stays when the user gets to the group, unless the
  sharpness is not known until then or the user decided about the group already
- **THEN** the photo that stays SHALL NOT change by itself while the group is shown
- **THEN** the system SHALL NOT remove a photo because of its sharpness
- **THEN** comparing the sharpness SHALL NOT delay the search noticeably or block the review

#### Scenario: Remember photos to keep
- **WHEN** the user decided to keep similar photos next to each other
- **THEN** later searches SHALL NOT present them together again, unless the user
  asks for them
- **THEN** photos without a decision SHALL be presented again
- **THEN** a new similar photo, or another file for one of them, SHALL be
  presented

#### Scenario: Apply decisions
- **WHEN** the user applies decisions about similar photos
- **THEN** the system SHALL ask for confirmation, and say what happens
- **THEN** files SHALL only be moved to the trash if the user chooses that there
- **THEN** the user SHALL be able to undo it if no file was moved to the trash

#### Scenario: Similar photos before an import
- **WHEN** the import view looks for similar photos, which it does unless the user turned that off
- **THEN** new photos that look like photos of the library SHALL be marked
- **THEN** they SHALL be imported unless the user decides otherwise
- **THEN** the system SHALL NOT offer one choice for all of them

#### Scenario: Similar photos at the same source
- **WHEN** the import view looks for similar photos, and new photos look like each other
- **THEN** the import view SHALL offer to compare them side by side before the import
- **THEN** each SHALL be imported unless the user skips it or it is identical to another one
- **THEN** photos that the user keeps together SHALL NOT be found as similar to each other
  again, also if the import continues after an interruption

#### Scenario: Similar photos on a camera
- **WHEN** the source is a camera that is connected by USB
- **THEN** similar photos SHALL be found with the small previews of the camera, without transferring the photos
- **THEN** black bars around a preview SHALL NOT make photos similar
- **THEN** no photo SHALL be marked as sharper, because small previews do not show that

#### Scenario: Stacks before an import
- **WHEN** the import view found groups of similar new photos
- **THEN** it SHALL show each group as one stack with the number of its photos, unless the user
  turns that off
- **THEN** each stack SHALL say whether its files are identical, a burst, have the same capture
  time, or only look similar
- **THEN** it SHALL say how many photos of the stack are imported
- **THEN** a stack SHALL NOT change which photos are imported

#### Scenario: Compare a group before an import
- **WHEN** the user compares the photos of a group and decides about one
- **THEN** the next photo without a decision SHALL be shown, and then the next group
- **THEN** a photo that the user calls better SHALL become the one that others are compared with,
  and the user SHALL be asked about the previous one again
- **THEN** skipping or keeping the rest of a group SHALL NOT change earlier decisions
- **THEN** the user SHALL be able to take back each decision until the comparison is closed

#### Scenario: Sharpest photos of a group
- **WHEN** a photo of a group of new photos is clearly less sharp than others
- **THEN** the sharpest photos SHALL be marked, and the comparison SHALL start with one of them
- **THEN** the system SHALL NOT skip or deselect a photo because of its sharpness
- **THEN** photos that only differ in light, noise, or slightly in what they show SHALL count as
  about as sharp
- **THEN** no photo SHALL be marked if all are about as sharp

#### Scenario: Import compared photos
- **WHEN** new photos were compared with the library before their import
- **THEN** the import SHALL store their perceptual hashes, also if it continues
  after an interruption
- **THEN** a file that changed since then SHALL NOT get the hash

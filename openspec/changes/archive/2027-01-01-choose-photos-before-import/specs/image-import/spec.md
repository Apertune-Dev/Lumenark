## MODIFIED Requirements

### Requirement: Comparing Duplicates

The import view SHALL let the user compare each possible duplicate with the
photos in the library before choosing what to do with it.

#### Scenario: Compare a photo
- **WHEN** the user opens the comparison
- **THEN** the new file and the photo in the library SHALL be shown side by side
- **THEN** zooming or moving one of them SHALL do the same to the other one
- **THEN** name, size, capture time, folder, and edits SHALL be shown, and
  differences SHALL stand out

#### Scenario: Several versions in the library
- **WHEN** the library has virtual copies or several photos that match
- **THEN** thumbnails of all of them SHALL be shown, and the user SHALL be able to
  compare with each

#### Scenario: Preview of a replacement
- **WHEN** the user chooses to replace a photo
- **THEN** the new file SHALL be shown with the edits of the library

#### Scenario: Many duplicates
- **WHEN** there are several duplicates of the same kind
- **THEN** the user SHALL be able to use one choice for all of them
- **THEN** thumbnails of all duplicates SHALL show their choice

#### Scenario: Photos on a camera
- **WHEN** the new file is on a camera
- **THEN** its small preview SHALL be shown, with a note about it, until the photo was copied from the camera
- **THEN** the copy SHALL be temporary, and it SHALL NOT count as an import

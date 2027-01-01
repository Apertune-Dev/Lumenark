# Library: Changes

## ADDED Requirements

### Requirement: Order of the Library

The library SHALL let the user choose the order of the photos above the grid: by capture time, import time, file name,
rating, or color label, each in both directions. By default, it SHALL show the photos taken last first. Photos that are
equal in the chosen order SHALL have the latest first. A photo without a capture time SHALL use the time of its import.

#### Scenario: Sort by rating
- **WHEN** a user chooses the rating as order
- **THEN** the grid SHALL show the photos with the highest rating first
- **THEN** it SHALL show those with the lowest first once the user chooses the other direction

#### Scenario: Same order everywhere
- **WHEN** a user chooses another order, and then goes to the next photo in the loupe view or in the filmstrip
- **THEN** it SHALL be the photo that is next in the grid

#### Scenario: Selected photos
- **WHEN** photos are selected and the user chooses another order
- **THEN** they SHALL stay selected, and the grid SHALL scroll to the one that was clicked last without Shift
- **THEN** the controls above the grid SHALL stay where they are

#### Scenario: Numbers in file names
- **WHEN** photos named "IMG_2.jpg" and "img_10.jpg" are sorted by file name
- **THEN** "IMG_2.jpg" SHALL be first

#### Scenario: Photos without a color label
- **WHEN** a user sorts by color label in any direction
- **THEN** photos without a label SHALL be after all others

#### Scenario: Changing what the photos are sorted by
- **WHEN** the library is sorted by rating or color label, and the user rates or labels one photo after another
- **THEN** each photo SHALL stay where it is, so that the next one is the one beside it
- **THEN** the photos SHALL be sorted again once the user chooses the order again, another filter, or another folder, when
  photos are added, and after a restart

#### Scenario: Filters and folders
- **WHEN** a user changes the filter, clears it, or chooses another folder
- **THEN** the order SHALL stay as it was chosen

#### Scenario: Order after a restart
- **WHEN** a user chooses an order and starts the application again
- **THEN** the library SHALL have this order
- **THEN** switching the settings profile, and taking that back, SHALL NOT change it

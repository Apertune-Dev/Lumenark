# Delta: Library

## ADDED Requirements

### Requirement: Faces in Similar Photos

The system SHALL help the user to find the photos of a group of similar photos that have sharp faces and open eyes.
The results SHALL only be hints. The system SHALL NOT skip, deselect, rate, or delete a photo because of them. It SHALL
NOT recognize who a person is. Photos and results SHALL NOT leave the computer.

#### Scenario: Blurred face in front of a sharp background
- **WHEN** similar photos show the same face, and it is clearly sharper in one of them
- **THEN** that photo SHALL be marked, even if the background is sharper in another one

#### Scenario: Closed eyes
- **WHEN** a person has closed eyes in one photo of a group, and open eyes in another one
- **THEN** the first photo SHALL have a mark that says how many people seem to have closed eyes

#### Scenario: Narrow eyes
- **WHEN** the eyes of a person are open but narrow in all photos of a group
- **THEN** they SHALL NOT be marked as closed

#### Scenario: Several people
- **WHEN** no photo of a group shows all people with open eyes
- **THEN** the photos with the fewest closed eyes SHALL be preferred

#### Scenario: Start of a comparison
- **WHEN** the user compares a group with people
- **THEN** the comparison SHALL start with a photo that has open eyes and sharp faces, if there is one, unless the
  search did not reach the group until then or the user decided about it already
- **THEN** the user SHALL be able to see the faces of both photos at a large size

#### Scenario: Faces that cannot be judged
- **WHEN** a face is too small, covered, or turned away
- **THEN** there SHALL NOT be a hint about it

#### Scenario: Photos without faces
- **WHEN** a group shows no faces
- **THEN** the sharpness of the whole photo SHALL be compared

#### Scenario: Large imports
- **WHEN** many new photos are searched for faces
- **THEN** the user SHALL be able to select, compare, and import photos during the search
- **THEN** only photos in groups SHALL be searched

#### Scenario: Turned off
- **WHEN** the user turns off hints about faces
- **THEN** photos SHALL NOT be searched for faces because of similar photos

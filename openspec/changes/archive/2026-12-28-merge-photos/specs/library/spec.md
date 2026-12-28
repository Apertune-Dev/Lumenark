## ADDED Requirements

### Requirement: Merge Selected Photos
The system SHALL offer to merge the selected photos in the Library. Merging SHALL run in the background with its progress, and
the user SHALL be able to stop it. The result SHALL be saved in the folder of the photo with the middle exposure, or in the middle of a panorama, SHALL be
added to the library and to the folders of that photo, and SHALL be selected.

#### Scenario: Merge three photos
- **WHEN** the user selects three RAW photos and chooses *Merge to HDR…*
- **THEN** a window asks whether to align them and to remove movement
- **AND** the merged photo appears in the grid afterwards, and is selected

#### Scenario: Merge a panorama
- **WHEN** the user selects overlapping RAW photos and chooses *Merge to Panorama…*
- **THEN** a window asks for the projection, and whether to crop empty edges
- **AND** the panorama appears in the grid afterwards, and is selected

#### Scenario: Nothing to merge
- **WHEN** fewer than two photos are selected
- **THEN** the action cannot be chosen

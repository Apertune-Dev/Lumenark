## ADDED Requirements

### Requirement: Merge Photos to HDR
The system SHALL merge two to nine RAW photos of the same camera with different exposures into one photo that has the
light of all of them. Each part of the result SHALL come from the photos that recorded it best: bright parts from short
exposures, and dark parts from long ones, where noise is weakest. The brightness of the result SHALL be that of the photo with the
middle exposure. Photos that cannot be merged SHALL be refused with the reason before anything is written.

#### Scenario: More contrast than one photo can have
- **WHEN** the user merges a dark, a normal, and a bright photo of a room with a window
- **THEN** the result looks as bright as the normal photo
- **AND** a lower exposure shows what is outside of the window, and the shadows slider shows dark corners with less noise than
  in the normal photo

#### Scenario: Photos that do not fit
- **WHEN** the photos are from different cameras, have different sizes, have all the same exposure, are not RAW photos, or
  show something else
- **THEN** nothing is written, and the user reads which of these is the reason

### Requirement: Alignment of Merged Photos
The system SHALL move, turn, and distort photos so that they fit to each other before it merges them, unless the user turns this
off. If a photo has too little structure for that, merging SHALL use it as it is and tell the user.

#### Scenario: Taken by hand
- **WHEN** the camera moved a little between the photos
- **THEN** edges in the result are as sharp as in the photos

### Requirement: Movement in Merged Photos
The system SHALL use only the photo with the middle exposure where something moved between the photos, unless the user
turns this off, as far as that photo is not white there.

#### Scenario: Somebody walks through the picture
- **WHEN** a person is in a different place in each photo
- **THEN** the result shows the person once

### Requirement: Merged Photos Are Edited like RAW Photos
The system SHALL write the result as a new DNG file with the light of the scene in the colors of the camera, with more than 16
stops of range, and with the camera, lens, and capture time of the photo with the middle exposure. It SHALL never replace a file, and never
change the originals. If merging fails or is stopped, no file SHALL stay behind.

#### Scenario: Edit the result
- **WHEN** the user opens a merged photo
- **THEN** white balance, camera profiles for this camera, lens profiles, and highlights work as for a RAW photo

#### Scenario: Merge the same photos again
- **WHEN** a merged photo with this name exists
- **THEN** the new one gets another name

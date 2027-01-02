## ADDED Requirements

### Requirement: Exports and Prints of Enlarged Edits

If the edits of a photo enlarge it, exports and prints SHALL do it too, without another setting. Sizes of an export SHALL count from the
enlarged photo. The network SHALL only run if the result has more pixels than the edited photo without it. Together with **Enlarge with
AI**, a photo SHALL be enlarged to at most four times its width and height.

#### Scenario: Export without a size
- **WHEN** a user exports a photo that its edits enlarge 3 times
- **THEN** the file SHALL have three times the width and height of the edited photo

#### Scenario: Small export
- **WHEN** a user exports it with a long edge that is shorter than that of the photo before the enlargement
- **THEN** the file SHALL have this size, and the network SHALL NOT run

#### Scenario: Too large
- **WHEN** the result would have more than 400 million pixels, or a side that is too long for the file format
- **THEN** the export of this photo SHALL fail with a message about its size before the enlargement starts

#### Scenario: JPEG of the camera
- **WHEN** the JPEG of the camera is exported without edits
- **THEN** it SHALL keep its size

#### Scenario: Print
- **WHEN** the place of such a photo on the page needs more pixels than the edited photo has
- **THEN** the network SHALL add them, up to the factor of the edit and 400 million pixels, and the usual interpolation the rest

#### Scenario: Stop an upload
- **WHEN** a user stops publishing a gallery while the network enlarges one of its photos
- **THEN** the network SHALL stop as well

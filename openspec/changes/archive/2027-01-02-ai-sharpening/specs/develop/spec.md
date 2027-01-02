## ADDED Requirements

### Requirement: AI Sharpening

Users SHALL be able to sharpen the whole photo, or what the mask of a layer selects, with a neural network and an amount from 0 to
100. It SHALL come after the removal of noise and before the other adjustments of the photo or layer, and work for RAW photos and
others. Light brighter than white SHALL stay. The edit graph SHALL contain only the amount and the network. The app SHALL stay usable
meanwhile, and show the photo without it until the result is ready.

#### Scenario: Whole photo
- **WHEN** a user turns on **AI sharpening** for the background
- **THEN** the app SHALL show its progress, and then a sharper photo
- **THEN** the sharpening that the photo started with SHALL be turned off, unless the user changed it, and come back when the user turns AI
  sharpening off

#### Scenario: Part of the photo
- **WHEN** a user turns it on in a layer with a mask
- **THEN** only what the mask selects SHALL become sharper, as much as the opacity of the layer allows

#### Scenario: Change the amount
- **WHEN** a user changes the amount, the mask, or another edit, or uses it in one more layer
- **THEN** the photo SHALL be shown with it, without running the network again

#### Scenario: Together with AI noise removal
- **WHEN** a photo also has AI noise removal
- **THEN** its noise SHALL be removed first, and the network SHALL NOT sharpen it
- **THEN** another amount of noise removal SHALL NOT run the sharpening network again

#### Scenario: Cropped, turned, and repaired photos
- **WHEN** a photo is cropped or turned, its lens is corrected, or a spot is repaired
- **THEN** the sharper details SHALL be where the photo has them, and a repaired spot SHALL stay repaired

#### Scenario: Export before it is ready
- **WHEN** a photo is exported or printed before it was sharpened, or without being open
- **THEN** it SHALL be sharpened first

#### Scenario: Use it for several photos
- **WHEN** a user copies the edits of such a photo to others, or saves them as a preset
- **THEN** the other photos SHALL be sharpened as well when they are opened or exported

#### Scenario: Take it back
- **WHEN** a user turns it off, undoes the step, or compares the photo with its state before the edits
- **THEN** the photo SHALL be shown as it was without it

#### Scenario: Network fails
- **WHEN** the network cannot run, or only a later version of the app knows it
- **THEN** the app SHALL say why, and show the photo without it

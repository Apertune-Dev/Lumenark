## ADDED Requirements

### Requirement: AI Noise Removal

Users SHALL be able to remove the noise of a whole photo with a neural network, with an amount from 0 to 100. It SHALL come before
all other edits, and work for RAW photos and others. Light brighter than white SHALL stay. The app SHALL stay usable
meanwhile, and show the photo with its noise until the result is ready.

#### Scenario: Turn it on
- **WHEN** a user turns on AI noise removal
- **THEN** the app SHALL show its progress, and then the photo without noise
- **THEN** the noise reduction that the photo started with SHALL be turned off, unless the user changed it

#### Scenario: Change the amount
- **WHEN** a user changes the amount
- **THEN** the photo SHALL be shown with it, without running the network again

#### Scenario: Export before it is ready
- **WHEN** a photo is exported before its noise was removed, or without being open
- **THEN** the export SHALL remove the noise first

#### Scenario: Use it for several photos
- **WHEN** a user copies the edits of a photo with AI noise removal to others
- **THEN** their noise SHALL be removed as well when they are opened or exported

#### Scenario: Compare with the original
- **WHEN** a user compares the photo with its state before the edits
- **THEN** that SHALL be shown with its noise

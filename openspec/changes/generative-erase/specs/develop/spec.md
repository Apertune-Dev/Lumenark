# Delta: Develop

## ADDED Requirements

### Requirement: Erasing Objects

The system SHALL replace an object that the user painted over with what a neural network expects behind it. It SHALL use
all strokes that were painted before the user starts it as one object. The network SHALL run in the background, and the
user SHALL see that it runs and be able to stop it. The original file SHALL NOT be modified.

#### Scenario: Erase a person
- **WHEN** a user paints over a person in front of a landscape, and starts erasing
- **THEN** the landscape SHALL continue where the person was, with details like its surroundings
- **THEN** everything outside of the painted area SHALL stay the same

#### Scenario: Several strokes
- **WHEN** a user paints several strokes before starting
- **THEN** all of them SHALL be erased together, as one step that can be undone

#### Scenario: Stopping
- **WHEN** a user stops erasing before it is done
- **THEN** the edits of the photo SHALL stay the same

#### Scenario: Another photo
- **WHEN** a user opens another photo while the network runs
- **THEN** the result SHALL NOT be added to the other photo

#### Scenario: Bring the object back
- **WHEN** a user deletes an erased object from the repairs
- **THEN** the object SHALL be visible again

### Requirement: Erased Objects Are Saved with the Edits

What replaces an erased object SHALL be saved with the edits of the photo, as one of its repairs. Showing and exporting the
photo SHALL NOT run the network again.

#### Scenario: Open the photo again
- **WHEN** a user opens a photo with an erased object, or exports it
- **THEN** it SHALL look like before, without waiting for the network

#### Scenario: Better network
- **WHEN** a new version of the application has another network
- **THEN** objects that were erased before SHALL look the same

#### Scenario: Adjustments and lens correction
- **WHEN** a user changes the exposure or the lens correction after erasing
- **THEN** the erased area SHALL change like its surroundings

## MODIFIED Requirements

### Requirement: Copying Repairs

The system SHALL copy repairs to other photos, at the same place of the camera sensor. A fitting
source SHALL be chosen for each photo again. Erased objects SHALL be left out, because what replaces them fits only to
their photo.

#### Scenario: Camera held differently
- **WHEN** repairs of a landscape photo are pasted into a portrait photo of the same camera
- **THEN** they SHALL cover the same dust

#### Scenario: Paste again
- **WHEN** a photo already has a repair at that place
- **THEN** it SHALL NOT get another one

#### Scenario: Photo that is not open
- **WHEN** repairs are pasted into photos of the Library
- **THEN** they SHALL be saved as a step in the history of each photo

#### Scenario: Erased objects
- **WHEN** a user copies the repairs of a photo with dust and an erased object
- **THEN** only the repairs of the dust SHALL be copied

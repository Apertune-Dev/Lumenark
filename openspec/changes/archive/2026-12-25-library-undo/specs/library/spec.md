# Library Spec Changes

## ADDED Requirements

### Requirement: Undo Changes in the Library

The system SHALL let users undo and redo changes of ratings, labels, flags, titles, captions,
creators, copyrights, locations, and keywords of photos, and which folders contain them, with
shortcuts and visible controls. It SHALL say what was undone. Steps SHALL be kept until the
application closes.

#### Scenario: Several photos
- **WHEN** a user rates several photos at once and undoes it
- **THEN** every photo SHALL have the rating it had before, after one step

#### Scenario: Redo
- **WHEN** a user undoes a change and redoes it
- **THEN** the photos SHALL be as they were after the change

#### Scenario: Changed by something else
- **WHEN** a value was changed since by something that is not a step, for example by a sidecar
- **THEN** undoing SHALL NOT replace this value

#### Scenario: Deleted folder
- **WHEN** a folder is deleted after photos were added to it or removed from it
- **THEN** undoing SHALL NOT add these photos to any other folder

### Requirement: Undo Removing Photos

The system SHALL let users undo removing photos from the library through the
catalog-only removal action. This SHALL restore their edits, history, metadata,
keywords, folders, and the JPEG file reference of a RAW and JPEG pair.
Filesystem trash deletion SHALL NOT create an undo step. After a successful
trash deletion, library undo/redo history SHALL be cleared so older steps cannot
restore catalog rows whose files are no longer present.

#### Scenario: Restore photos
- **WHEN** a user removes photos with the catalog-only action and undoes it
- **THEN** the photos SHALL be in the library as before, and SHALL be selected

#### Scenario: Imported again
- **WHEN** a removed photo was imported again before the removal is undone
- **THEN** the restored photo SHALL be added as a virtual copy, and both SHALL keep their edits

#### Scenario: Files were moved to trash
- **WHEN** a user successfully moves photos to the OS trash
- **THEN** Lumenark SHALL NOT offer to undo that filesystem action
- **THEN** older undo/redo steps SHALL NOT restore the removed catalog entries

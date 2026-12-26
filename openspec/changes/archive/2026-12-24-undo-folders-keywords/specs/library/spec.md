# Library Spec Changes

## ADDED Requirements

### Requirement: Undo Changes of Folders and Keywords

The system SHALL let users undo and redo creating, renaming, moving, merging, and deleting virtual
folders and keywords, changing the rules of smart folders, and changing the settings of projects.

#### Scenario: Deleted folder
- **WHEN** a user deletes a folder and undoes it
- **THEN** the folder, everything inside of it, and its photos SHALL be as before

#### Scenario: Merged keywords
- **WHEN** a user merges a keyword into another one and undoes it
- **THEN** both SHALL exist again, each on the photos that had it before

#### Scenario: Earlier steps
- **WHEN** a user adds photos to a folder, deletes it, and undoes both
- **THEN** the folder SHALL exist without these photos

#### Scenario: Name is taken
- **WHEN** an import created a folder with the name of a deleted one before the deletion is undone
- **THEN** both SHALL exist, and the restored one SHALL have a number

#### Scenario: Photos were added by an import
- **WHEN** a user undoes creating a folder that got photos by an import
- **THEN** the folder SHALL stay

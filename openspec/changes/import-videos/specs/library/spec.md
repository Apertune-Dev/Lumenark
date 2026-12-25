# Library Spec Changes

## ADDED Requirements

### Requirement: Videos in the Library

The library SHALL show videos next to photos. Ratings, labels, keywords, folders, and removing SHALL work
the same for both.

#### Scenario: Open a video
- **WHEN** the user double-clicks a video, or chooses **Open** in its context menu
- **THEN** the default program of the system for its format SHALL play it

#### Scenario: No program for videos
- **WHEN** the system has no program for a video, or the file is missing
- **THEN** a message SHALL say so

#### Scenario: Going through photos
- **WHEN** the user goes to the next photo in the loupe, the comparison, or Develop
- **THEN** videos SHALL be skipped, and no other program SHALL start

#### Scenario: Photos and videos are selected
- **WHEN** the user edits or exports a selection that contains videos
- **THEN** only the photos SHALL be used

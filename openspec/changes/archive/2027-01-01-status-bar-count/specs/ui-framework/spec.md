# UI Framework Spec Changes

## ADDED Requirements

### Requirement: Status Bar

The status bar SHALL show the latest message, and at its end what runs in the background, was found, or is left to do. Numbers at
its end SHALL only be about that. The size of the library SHALL NOT be there, because beside the moving circle it looks like the
number of photos that are being changed. The Library shows it in its sidebar.

#### Scenario: Nothing runs
- **WHEN** nothing runs in the background
- **THEN** the end of the status bar SHALL NOT show how many photos the library has, in any module

#### Scenario: Work on one photo
- **WHEN** the noise of the open photo is removed, and the library has 5000 photos
- **THEN** the status bar SHALL show the moving circle without the number 5000

#### Scenario: Work on several photos
- **WHEN** an import runs
- **THEN** the status bar SHALL show how many of its photos are done, and how many it has

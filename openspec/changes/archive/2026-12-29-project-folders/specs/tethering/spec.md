# Delta: Tethering

## ADDED Requirements

### Requirement: Session in a Project Folder

If a tethered session adds its photos to a project that has a folder on disk, the system SHALL suggest its folder for
originals as the place for the session folder. The user SHALL be able to choose another place.

#### Scenario: Session of a project
- **WHEN** a user starts a session named "Portraits" for a project with a folder on disk
- **THEN** the captures SHALL be saved in the folder "Portraits" inside of the folder for originals of the project

#### Scenario: Next session without a project
- **WHEN** a user then starts a session for no project
- **THEN** the system SHALL suggest the place that was used for the last session outside of projects with a folder

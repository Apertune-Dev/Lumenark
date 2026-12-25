# Spec Changes: Library

## ADDED Requirements

### Requirement: Looks and Plugins in Backups

Backups SHALL contain the imported looks, camera profiles, and plugins of the user. Restoring a
backup SHALL add those that are not on the computer, even if the user keeps the current settings.
It SHALL NOT replace or remove any that are there.

#### Scenario: New computer
- **WHEN** a user restores a backup on a computer without any looks and plugins
- **THEN** photos SHALL look as they did when the backup was created, without a restart
- **THEN** plugins that were switched off SHALL be switched off

#### Scenario: Other version of a plugin
- **WHEN** a plugin in the backup is installed in another version
- **THEN** the installed one SHALL stay, and the application SHALL name it

#### Scenario: Something is missing
- **WHEN** photos of the restored catalog use looks, camera profiles, or plugins that are not on
  the computer
- **THEN** the application SHALL list them with the number of photos, and tell how to add them

#### Scenario: Damaged file
- **WHEN** a look or plugin in the backup is damaged
- **THEN** it SHALL NOT be added, and the application SHALL name it
- **THEN** everything else SHALL be restored

#### Scenario: New look
- **WHEN** a user imported a look or installed a plugin since the last backup
- **THEN** this SHALL count as a change when the application decides whether to ask for a backup

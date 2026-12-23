## MODIFIED Requirements

### Requirement: Catalog Backup and Restore

The system SHALL support creating timestamped backups of the catalog file and
restoring from backup. Backups SHALL be checked after they are created.

#### Scenario: Close the application
- **WHEN** the user closes the application, the catalog changed since the last backup, and the
  chosen interval has passed
- **THEN** the application SHALL ask whether to create a backup
- **THEN** it SHALL close after the backup is created, or without one if the user chooses that
- **THEN** old backups SHALL be pruned according to the retention policy after a new one is created,
  except for manual ones

#### Scenario: No reason to ask
- **WHEN** the catalog did not change since the last backup, contains no photos, or the user turned
  the question off
- **THEN** the application SHALL close without asking

#### Scenario: Backup fails while closing
- **WHEN** the backup cannot be created
- **THEN** the application SHALL stay open, show the reason, and offer to try again or close anyway

#### Scenario: Manual backup
- **WHEN** the user chooses to back up in the window for backups
- **THEN** a backup SHALL be created, and never deleted automatically

#### Scenario: No backup without consent
- **WHEN** the user did not ask for a backup or agree to one
- **THEN** none SHALL be created, except for the one before restoring

#### Scenario: Restore a backup
- **WHEN** a user restores a backup
- **THEN** the current catalog SHALL be backed up first
- **THEN** the library and all edits SHALL be those of the backup

#### Scenario: Unusable backup
- **WHEN** a user tries to restore a file that is damaged or not a catalog
- **THEN** the current catalog SHALL NOT change

#### Scenario: Damaged catalog
- **WHEN** the catalog cannot be opened at the start
- **THEN** the available backups SHALL be shown
- **THEN** the damaged file SHALL be kept when a backup is restored

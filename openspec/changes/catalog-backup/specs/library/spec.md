## MODIFIED Requirements

### Requirement: Catalog Backup and Restore

The system SHALL support creating timestamped backups of the catalog file and
restoring from backup. Backups SHALL be checked after they are created.

#### Scenario: Scheduled backup
- **WHEN** catalog backup is enabled with a daily schedule, and the last backup is older than a day
- **THEN** a backup SHALL be created in the background while the app is open
- **THEN** old backups SHALL be pruned according to the retention policy, except for those that the
  user created

#### Scenario: Nothing changed
- **WHEN** the catalog did not change since the last backup, or contains no photos
- **THEN** no automatic backup SHALL be created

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

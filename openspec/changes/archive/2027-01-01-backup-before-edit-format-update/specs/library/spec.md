# Library Spec Changes

## MODIFIED Requirements

### Requirement: Catalog Backup and Restore

The system SHALL support creating timestamped backups of the catalog file and
restoring from backup. Backups SHALL be checked after they are created, and
SHALL contain the settings and presets of the application.

#### Scenario: Close the application
- **WHEN** the user closes the application, the catalog or the presets changed since the last backup, and the
  chosen interval has passed
- **THEN** the application SHALL ask whether to create a backup
- **THEN** it SHALL close after the backup is created, or without one if the user chooses that
- **THEN** old backups SHALL be pruned according to the retention policy after a new one is created,
  except for manual ones and those from before an update

#### Scenario: No reason to ask
- **WHEN** neither the catalog nor the presets changed since the last backup, contains no photos, or the user turned
  the question off
- **THEN** the application SHALL close without asking

#### Scenario: Backup fails while closing
- **WHEN** the backup cannot be created
- **THEN** the application SHALL stay open, show the reason, and offer to try again or close anyway

#### Scenario: Manual backup
- **WHEN** the user chooses to back up in the window for backups
- **THEN** a backup SHALL be created, and never deleted automatically

#### Scenario: Update of the catalog format
- **WHEN** the application or the MCP server opens a catalog from an older version, whose format it has to change
- **THEN** the catalog SHALL be backed up in its old format before anything in it changes
- **THEN** the latest three of these backups SHALL be kept, no matter how many other backups there are

#### Scenario: Update of the format of saved edits
- **WHEN** the application or the MCP server opens a catalog that was last used by a version with an older format of saved
  edits, also if the format of the catalog is the same
- **THEN** the catalog SHALL be backed up in the same way, because the older version cannot open photos that are imported or
  edited from now on
- **THEN** opening it again with the same version SHALL NOT create another one of these backups

#### Scenario: Backup before an update fails
- **WHEN** the backup before a change of the format of the catalog or of saved edits cannot be created
- **THEN** the application SHALL NOT change the catalog until the user chooses to try again or to continue without a
  backup
- **THEN** the MCP server SHALL stop with the reason

#### Scenario: No backup without consent
- **WHEN** the user did not ask for a backup or agree to one
- **THEN** none SHALL be created, except for the ones before restoring and before a change of the format
  of the catalog or of saved edits

#### Scenario: Restore a backup
- **WHEN** a user restores a backup
- **THEN** the current catalog SHALL be backed up first
- **THEN** the library and all edits SHALL be those of the backup

#### Scenario: Restore settings and presets
- **WHEN** a user restores a backup and chooses to restore settings and presets as well
- **THEN** those of the backup SHALL be used without a restart, except for the settings of backups
- **THEN** the files from before SHALL be kept

#### Scenario: Keep settings and presets
- **WHEN** a user restores a backup without them, or the backup does not contain any
- **THEN** the current settings and presets SHALL NOT change

#### Scenario: Unusable backup
- **WHEN** a user tries to restore a file that is damaged or not a catalog
- **THEN** the current catalog SHALL NOT change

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
  except for manual ones and those from before a change of the format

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

#### Scenario: Backup before an update fails
- **WHEN** the backup before a change of the format cannot be created
- **THEN** the application SHALL NOT change the catalog until the user chooses to try again or to continue without a
  backup
- **THEN** the MCP server SHALL stop with the reason

#### Scenario: No backup without consent
- **WHEN** the user did not ask for a backup or agree to one
- **THEN** none SHALL be created, except for the ones before restoring and before a change of the format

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

## ADDED Requirements

### Requirement: Damaged Catalog

The system SHALL find out whether the catalog, which is the database with the library and all edits, is damaged. It SHALL
offer to repair it, then to restore the latest backup that is intact, and then to start with an empty library. It SHALL
NOT replace the catalog without the consent of the user to repair, restore, or reset it, and SHALL keep the damaged file.

#### Scenario: Catalog cannot be opened
- **WHEN** the catalog cannot be opened at the start because it is damaged
- **THEN** the application SHALL ask whether to try to repair it, show the backups, or close

#### Scenario: Damage that opening does not find
- **WHEN** the catalog was opened, but reading all of it in the background finds damage
- **THEN** the application SHALL ask the same, and the user SHALL be able to continue without repairing it

#### Scenario: Other reasons
- **WHEN** the catalog cannot be opened because something else uses it, it cannot be accessed, or it is from a newer version
- **THEN** the application SHALL show the reason, and SHALL NOT offer to repair or reset it

#### Scenario: Repair without loss
- **WHEN** the user agrees to a repair, and no loss is found
- **THEN** the repaired catalog SHALL be used, and the application SHALL say where the damaged one is

#### Scenario: Repair with loss
- **WHEN** a part of the catalog cannot be read
- **THEN** the application SHALL show how many photos, edits, and other entries are lost at least, the known files of lost
  photos, and the time and the number of photos of the latest intact backup
- **THEN** the user SHALL choose between the repaired catalog and the backup, and nothing SHALL change before
- **THEN** projects that are shared through a Hub SHALL be disconnected in the repaired catalog, so that lost photos are not
  removed for others
- **THEN** existing sidecars SHALL NOT be replaced without asking, because they can contain what is lost

#### Scenario: Repair fails
- **WHEN** no photo can be saved from a catalog that has some, or its structure cannot be read
- **THEN** the application SHALL offer the latest intact backup, and skip damaged ones

#### Scenario: No usable backup
- **WHEN** the catalog cannot be repaired, and no backup in the folder is intact
- **THEN** the application SHALL offer an empty library, and ask again before it creates one

#### Scenario: New tables
- **WHEN** a new version of the catalog format adds a table that repairing does not know
- **THEN** an automatic test SHALL fail

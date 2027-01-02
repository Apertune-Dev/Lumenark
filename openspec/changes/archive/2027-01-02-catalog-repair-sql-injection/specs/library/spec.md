## MODIFIED Requirements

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

#### Scenario: Crafted schema names
- **WHEN** a catalog contains tables, columns, or indexes whose names have characters that could break out of a quoted
  name, such as a double quote
- **THEN** repairing SHALL treat every name only as a name, and SHALL NOT compile any part of it as SQL
- **THEN** the names SHALL NOT change which rows are saved or what the repair reports

## ADDED Requirements

### Requirement: Logos in Backups

Backups SHALL contain the logos that the user added for watermarks. Restoring a backup SHALL add those that are not on
the computer, even if the user keeps the current settings, because projects use them. It SHALL NOT replace or remove any.

#### Scenario: New computer
- **WHEN** a user restores a backup on a computer without the logos
- **THEN** exports from projects with a logo as their watermark SHALL have it

#### Scenario: Damaged logo
- **WHEN** a logo in the backup is damaged
- **THEN** it SHALL NOT be added, and the application SHALL name it

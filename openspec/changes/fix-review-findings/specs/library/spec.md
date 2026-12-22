# Library Spec Delta

## ADDED Requirements

### Requirement: No Silent Loss of Edits

If edits cannot be saved, the system SHALL tell the user and SHALL try again until
it works.

#### Scenario: Catalog is in use
- **WHEN** another program blocks the catalog while a user edits
- **THEN** the edits SHALL be saved once the catalog is available again

#### Scenario: Open another photo with unsaved edits
- **WHEN** edits still cannot be saved when a user opens another photo
- **THEN** the user SHALL decide whether to lose them

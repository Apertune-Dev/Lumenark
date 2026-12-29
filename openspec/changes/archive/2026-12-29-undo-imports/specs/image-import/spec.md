## ADDED Requirements

### Requirement: Confirm Stopping an Import

The system SHALL ask before it stops an import that is running, and SHALL continue the import until
the user answers.

#### Scenario: Stop
- **WHEN** a user chooses to stop an import
- **THEN** the system SHALL show how many files are done, and that the others can be imported later
- **THEN** the import SHALL only stop if the user confirms it, and closing the question SHALL NOT stop it

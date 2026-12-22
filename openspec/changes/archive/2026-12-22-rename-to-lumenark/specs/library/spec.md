# Library Spec Delta

## ADDED Requirements

### Requirement: Catalogs from Before the Rename

The application was called Apertune. It SHALL keep edits saved under that name.

#### Scenario: First start after the rename
- **WHEN** no Lumenark catalog exists and a default Apertune catalog does
- **THEN** the application SHALL start with a copy of the Apertune catalog
- **THEN** the Apertune catalog SHALL NOT be changed

#### Scenario: Copy fails
- **WHEN** the Apertune catalog cannot be copied
- **THEN** the application SHALL report the error
- **THEN** it SHALL NOT create an empty catalog in its place

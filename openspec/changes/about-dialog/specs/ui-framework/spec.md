# Delta: UI Framework

## ADDED Requirements

### Requirement: About Dialog

The application SHALL provide an About dialog that shows the version of
the application, its license, and the credits of the data and data
sources it bundles or uses. Each credit SHALL name the source and its
license, with a link where the license requires one. The credits SHALL
include the lens database, and SHALL gain an entry for every data
source the application adds, such as map tiles and place-name data.

The application SHALL provide a menu next to its logo in the top-left
corner of the main window, from which the About dialog SHALL be
openable.

#### Scenario: Open the About dialog
- **WHEN** a user opens the About dialog
- **THEN** the dialog SHALL show the version of the application, its Apache-2.0 license, and the list of credits

#### Scenario: Open from the application menu
- **WHEN** a user chooses About in the menu next to the application logo
- **THEN** the About dialog SHALL open

#### Scenario: Lens data credit
- **WHEN** a user opens the About dialog
- **THEN** the credits SHALL include the Lensfun lens database with its CC BY-SA 3.0 license and a link to the license

#### Scenario: Credit for every data source
- **WHEN** the application bundles or uses a data source whose license requires attribution
- **THEN** the About dialog SHALL list a credit naming the source and its license

# Delta: UI Framework

## MODIFIED Requirements

### Requirement: About Dialog

The application SHALL provide an About dialog that shows the version of
the application, its license, and the credits of the data and data
sources it bundles or uses. Each credit SHALL name the source and its
license, with a link where the license requires one. The credits SHALL
include the lens database, and SHALL gain an entry for every data
source the application adds, such as map tiles and place-name data.

The application SHALL provide a menu button with a hamburger icon in
the main window's toolbar, in place of a dedicated settings button.
The menu SHALL contain entries for the settings, the catalog backups,
reporting a problem, the About dialog, and exiting the application. All but the last open
their windows; the exit entry closes the application like the
window's close button.

#### Scenario: Open the About dialog
- **WHEN** a user opens the About dialog
- **THEN** the dialog SHALL show the version of the application, its Apache-2.0 license, and the list of credits

#### Scenario: Open from the application menu
- **WHEN** a user chooses About in the hamburger menu
- **THEN** the About dialog SHALL open

#### Scenario: Application menu entries
- **WHEN** a user opens the hamburger menu
- **THEN** it SHALL show entries for the settings, the catalog backups, reporting a problem, the About dialog, and exit

#### Scenario: Exit from the application menu
- **WHEN** a user chooses Exit in the hamburger menu
- **THEN** the application SHALL close like the window's close button, saving settings and edits

#### Scenario: Lens data credit
- **WHEN** a user opens the About dialog
- **THEN** the credits SHALL include the Lensfun lens database with its CC BY-SA 3.0 license and a link to the license

#### Scenario: Credit for every data source
- **WHEN** the application bundles or uses a data source whose license requires attribution
- **THEN** the About dialog SHALL list a credit naming the source and its license

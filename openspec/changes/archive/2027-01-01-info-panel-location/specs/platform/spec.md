# Delta: Platform

## MODIFIED Requirements

### Requirement: Problem Report

The application menu SHALL have an entry to report a problem. It SHALL show a report with the version, the system, the
graphics card with its driver, the language, the format, camera, and size of the photo that is or was open, and the log. The user SHALL be
able to read and change the report before copying it. The application SHALL NOT send it, and SHALL NOT put any of it into
the address of the form that it opens.

#### Scenario: Report a problem
- **WHEN** the user chooses to copy the report and open the form
- **THEN** the report with the changes of the user SHALL be in the clipboard
- **THEN** the form for bugs on GitHub SHALL open in the browser, without data of the report

#### Scenario: Photo before a crash
- **WHEN** a photo was open at the crash, also if the log was shortened
- **THEN** the report about it SHALL have the format, camera, and size of that photo
- **WHEN** the crash happened while the photo that the user opens was read
- **THEN** the report SHALL have its format instead

#### Scenario: Report about the other session
- **WHEN** the user changes a report, shows the one about the other session, and comes back, or chooses the menu entry while it is open
- **THEN** the report SHALL still have the changes

#### Scenario: Private names
- **WHEN** the log contains paths in the home folder or on a drive of the user
- **THEN** the report SHALL NOT show the home folder and the name of the user in them
- **THEN** it SHALL say that names of photos and folders can still be in it

#### Scenario: Private places
- **WHEN** the log says that parts of the map for a photo with a location could not be loaded
- **THEN** the report SHALL NOT say which area they show

#### Scenario: Long log
- **WHEN** the log is longer than an issue on GitHub can be
- **THEN** the report SHALL have its start and its end, and say that lines are left out

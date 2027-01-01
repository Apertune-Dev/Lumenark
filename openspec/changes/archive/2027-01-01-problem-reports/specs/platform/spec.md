# Delta: Platform

## ADDED Requirements

### Requirement: Session Log

The application SHALL store what it logs in a file for each session, in the local data folder of the user. It SHALL
keep the logs of the last five sessions, and limit the size of each. A panic SHALL be logged with its place and its stack.
The log SHALL NOT contain API keys or other secrets.

#### Scenario: Crash in the app
- **WHEN** the application ends because of a panic
- **THEN** the log of that session SHALL contain its message, its place in the code, and its stack, with names as far as the
  package has them

#### Scenario: Very long session
- **WHEN** a log gets longer than its limit
- **THEN** its start with the version and the graphics card, and its latest lines SHALL be kept

#### Scenario: No space for the log
- **WHEN** the log cannot be stored
- **THEN** the application SHALL work as usual

#### Scenario: Failed start on Windows and macOS
- **WHEN** the window cannot be opened
- **THEN** the message about it SHALL say where the log is

### Requirement: Question After a Crash

The application SHALL ask at its start whether to report a problem if the previous session did not end normally, also if
the cause was a driver or a library of the system. It SHALL ask once for each such session.

#### Scenario: Start after a crash
- **WHEN** the application starts after a crash
- **THEN** it SHALL ask whether to show a report, and say when that is not needed
- **THEN** the report SHALL have the version and the graphics card of the session that crashed

#### Scenario: The user does not want to report it
- **WHEN** the user declines
- **THEN** the next start SHALL NOT ask about the same crash
- **THEN** the report about it SHALL stay available from the menu as long as its log exists

#### Scenario: Normal end
- **WHEN** the user closes the application and starts it again
- **THEN** it SHALL NOT ask

#### Scenario: Two windows
- **WHEN** the application starts while another one is still running
- **THEN** the running one SHALL NOT be taken for a crash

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

#### Scenario: Long log
- **WHEN** the log is longer than an issue on GitHub can be
- **THEN** the report SHALL have its start and its end, and say that lines are left out

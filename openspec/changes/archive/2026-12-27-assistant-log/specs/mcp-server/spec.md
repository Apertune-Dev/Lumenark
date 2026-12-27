# MCP Server Delta

## ADDED Requirements

### Requirement: Changes by Assistants in the Application

The application SHALL have a window with the entries of the audit log, the latest first, up to a fixed number. It SHALL
only read the log. Users SHALL NOT be able to change or delete entries there.

#### Scenario: Read the log
- **WHEN** the user opens the window
- **THEN** each entry SHALL show its time, what the assistant did with the new value, and the number of photos
- **THEN** an entry that failed, was refused, worked only in part, or was interrupted SHALL say so
- **THEN** the tool and the complete detail SHALL be available for each entry

#### Scenario: Changes while the window is open
- **WHEN** an assistant changes something while the window is open
- **THEN** the entry SHALL appear without opening the window again

#### Scenario: Show the photos
- **WHEN** the user asks for the photos of an entry
- **THEN** the Library SHALL show all photos and select those of the entry
- **WHEN** the library has none of these photos any more
- **THEN** the application SHALL say so instead

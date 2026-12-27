# UI Framework Delta

## ADDED Requirements

### Requirement: Hub Settings

The Collaboration page of the settings SHALL have a switch for the Lumenark Hub. The server address, the port, and all
functions for the connection SHALL only be available while it is on.

#### Scenario: Turn the switch on
- **WHEN** a user turns the switch on for the first time
- **THEN** the fields for the server and the port SHALL appear, with a button to connect
- **AND** nothing SHALL be sent before the user clicks it

#### Scenario: Connected
- **WHEN** the application is connected
- **THEN** the page SHALL show the server, its version, the computers with access, and buttons to add a computer, to
  disconnect this one, and, for the owner of the Hub, to create a new recovery code

#### Scenario: Change the server
- **WHEN** a user changes the address of a connected Hub
- **THEN** the application SHALL explain that the new server needs its own setup, and that shared projects stop syncing

### Requirement: Icon of Shared Projects

Shared projects SHALL have a cloud icon in the sidebar. Its shape SHALL
say whether everything is synced, changes are transferred, there is no connection, or a decision is needed. The state
SHALL NOT depend on color alone, and SHALL be available as a tooltip and for screen readers.

#### Scenario: Normal project
- **WHEN** a project is not shared
- **THEN** it SHALL have no cloud icon

#### Scenario: Everything is synced
- **WHEN** all changes of a shared project were sent and received
- **THEN** the icon SHALL be a cloud with a check, and the tooltip SHALL say when it was synced last

#### Scenario: No connection
- **WHEN** the Hub cannot be reached or is turned off
- **THEN** the icon SHALL be a crossed-out cloud, and the tooltip SHALL say how many changes wait

#### Scenario: Conflict
- **WHEN** a shared project has a conflict
- **THEN** the icon SHALL have an exclamation mark, and clicking it SHALL open the conflicts

### Requirement: Functions for Shared Projects

The menu of a project SHALL have the functions for sharing it. Sharing SHALL only be offered while the Hub is on, and only to
the owner of the Hub.

#### Scenario: Menu of a project
- **WHEN** the owner of the Hub opens the menu of a project that is not shared
- **THEN** it SHALL offer to share it

#### Scenario: Menu of a shared project
- **WHEN** the owner opens the menu of a shared project
- **THEN** it SHALL offer to invite, to show the members, to sync now, and to stop sharing

#### Scenario: Join
- **WHEN** a user opens the window for shared projects while the Hub is on
- **THEN** it SHALL list the projects of this computer, and those that are only in the Hub
- **AND** it SHALL offer to join one with the code of an invitation

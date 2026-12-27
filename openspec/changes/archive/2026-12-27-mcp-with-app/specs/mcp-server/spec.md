# MCP Server Delta

## ADDED Requirements

### Requirement: Simultaneous Use

The desktop application and one MCP server SHALL be able to use a catalog at the
same time, as separate processes, and either SHALL be able to start or end first.
Neither SHALL replace edits of a photo that it has not read.

#### Scenario: Changes by the user
- **WHEN** the user rates, edits, or imports photos, or saves a preset, while a server is running
- **THEN** the next request to the server SHALL use the new state

#### Scenario: Changes by an assistant
- **WHEN** an assistant changes photos while the application is open
- **THEN** the application SHALL show the changes and a message within a few seconds
- **THEN** new edits of the open photo SHALL be shown, and SHALL be a step that the user can undo

#### Scenario: Both edit a photo
- **WHEN** an assistant edits the open photo before edits of the user are saved
- **THEN** the edits of the user SHALL be saved and stay the current ones
- **THEN** those of the assistant SHALL stay in the history, and a message SHALL say so

#### Scenario: The user was faster
- **WHEN** the edits of a photo change between reading and saving them for an assistant
- **THEN** nothing SHALL be saved, and the assistant SHALL get an error that says why

#### Scenario: Restored backup
- **WHEN** the user restores a backup while a server is running
- **THEN** the next request SHALL use the restored catalog

## MODIFIED Requirements

### Requirement: Embedded MCP Server

The MCP server SHALL be part of the desktop application, as the command
`lumenark mcp`. It SHALL open no window and use the catalog of the application
unless another one is given. The settings SHALL show what users add to an
assistant, with and without permission for changes. Streamable HTTP for network
clients remains follow-up work.

#### Scenario: Connect an assistant
- **WHEN** a user adds the copied settings to an assistant and starts it
- **THEN** the assistant SHALL be able to list the tools and use the library of the application

#### Scenario: Without permission for changes
- **WHEN** the user turns off "Allow changes" before copying the settings
- **THEN** the server SHALL start in read-only mode

### Requirement: Headless Mode

The system SHALL provide a headless `lumenark-mcp` binary for a specified
catalog, without desktop UI. It uses stdio and one synchronized
catalog/library/preset owner. It SHALL hold advisory identity/path locks for
those files before catalog opening and until shutdown. Existing-file identity
locks SHALL unify symlink and hard-link aliases. Locks coordinate MCP
servers only, not the desktop application, which can use the catalog at the same
time. Network transport remains follow-up work.

#### Scenario: Headless server
- **WHEN** a user runs `lumenark-mcp --catalog /path/to/catalog.lumcat`
- **THEN** the MCP server SHALL start without launching any UI
- **THEN** the library, develop, resource, prompt, audit, and settings
  operations SHALL be available over `rmcp` stdio

#### Scenario: Reject a second headless owner
- **WHEN** a second headless server tries to open the same catalog or configuration files
- **THEN** the second server SHALL fail before catalog migration or serving requests
- **THEN** the first server SHALL retain ownership until it exits

#### Scenario: Reject an aliased headless owner
- **WHEN** two servers use symlink, hard-link, or pathname aliases for the same existing files
- **THEN** canonical paths and platform file identities SHALL map them to one lock and the second SHALL fail
- **THEN** file-backed construction SHALL acquire ownership before migration

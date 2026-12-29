# Delta: MCP Server

## ADDED Requirements

### Requirement: Imports into Projects with a Folder

`import_folder` SHALL use the folder on disk of a project in the same way as the application suggests it. The server SHALL
show clients whether a project has a folder on disk, and SHALL NOT let them set, change, or remove it.

#### Scenario: Import into a project
- **WHEN** an MCP client imports a folder into a project with a folder on disk, and does not say whether to copy the files
- **THEN** the photos SHALL be copied to the folder for originals of the project, and the source files SHALL stay

#### Scenario: Leave the files where they are
- **WHEN** the client asks for an import without copying
- **THEN** the files SHALL be added to the project from where they are

#### Scenario: Project folder is missing
- **WHEN** the folder of the project is not there
- **THEN** the tool SHALL return an error that names the project, and SHALL NOT write any file

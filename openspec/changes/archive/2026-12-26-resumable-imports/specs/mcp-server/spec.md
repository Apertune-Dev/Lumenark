# MCP Server Spec Changes

## ADDED Requirements

### Requirement: Import Status Is Read-Only

`import_status` SHALL show the state, progress, and result of the imports that the application has
recorded. It SHALL NOT start, continue, stop, or change an import.

#### Scenario: Import is running in the application
- **WHEN** an MCP client calls `import_status` during an import
- **THEN** the result SHALL have the number of handled files and of all files

#### Scenario: Failed files
- **WHEN** an MCP client calls `import_status` with the ID of an import
- **THEN** the result SHALL list the failed files with their reasons, limited to a fixed number

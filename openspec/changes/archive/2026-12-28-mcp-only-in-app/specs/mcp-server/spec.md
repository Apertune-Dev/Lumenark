# MCP Server Spec Changes

## MODIFIED Requirements

### Requirement: Headless Mode

The application SHALL provide the server as `lumenark mcp`, also for a specified
catalog, without desktop UI. Releases SHALL NOT contain a separate program or
package for it. It uses stdio and one synchronized
catalog/library/preset owner. It SHALL hold advisory identity/path locks for
those files before catalog opening and until shutdown. Existing-file identity
locks SHALL unify symlink and hard-link aliases. Locks coordinate MCP
servers only, not the desktop application, which can use the catalog at the same
time. Network transport remains follow-up work.

#### Scenario: Headless server
- **WHEN** a user runs `lumenark mcp --catalog /path/to/catalog.lumcat`
- **THEN** the MCP server SHALL start without launching any UI
- **THEN** the library, develop, resource, prompt, audit, and settings
  operations SHALL be available over `rmcp` stdio

#### Scenario: Release
- **WHEN** a release is built
- **THEN** it SHALL contain packages of the application only, and no packages of `lumenark-mcp`

#### Scenario: Reject a second headless owner
- **WHEN** a second headless server tries to open the same catalog or configuration files
- **THEN** the second server SHALL fail before catalog migration or serving requests
- **THEN** the first server SHALL retain ownership until it exits

#### Scenario: Reject an aliased headless owner
- **WHEN** two servers use symlink, hard-link, or pathname aliases for the same existing files
- **THEN** canonical paths and platform file identities SHALL map them to one lock and the second SHALL fail
- **THEN** file-backed construction SHALL acquire ownership before migration

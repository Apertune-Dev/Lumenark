# MCP Server Spec Changes

## MODIFIED Requirements

### Requirement: Headless Mode

The system SHALL provide a headless mode (`lumenark-mcp` binary) that runs
the MCP server without the desktop UI, operating on a specified catalog file.

Phase 1 implements this over the stdio transport with read-only library
tools; further transports and tools are follow-up phases.

#### Scenario: Headless server
- **WHEN** a user runs `lumenark-mcp --catalog /path/to/catalog.lumcat`
- **THEN** the MCP server SHALL start without launching any UI
- **THEN** the read-only library tools SHALL be available

### Requirement: Library Tools

The MCP server SHALL expose the following library operations as tools:
`library_search`, `library_get_image`, `library_list_folders`,
`library_create_folder`, `library_add_tags`, `library_set_rating`,
`library_set_label`, `library_flag`.

Phase 1 implements the three read-only tools (`library_search`,
`library_get_image`, `library_list_folders`). The write tools are a
follow-up phase.

#### Scenario: Search via MCP
- **WHEN** an MCP client calls `library_search` with a query and min rating
- **THEN** the server SHALL return matching image IDs and summary metadata

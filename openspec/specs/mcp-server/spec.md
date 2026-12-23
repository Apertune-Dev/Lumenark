# MCP Server Spec

Model Context Protocol (MCP) server exposing Lumenark's library, editing, and
AI operations to external AI agents and automation tools. Built with `rmcp`
(the official Rust MCP SDK).

## Requirements

### Requirement: Embedded MCP Server

The desktop application SHALL embed an MCP server that can be enabled or
disabled in settings. When enabled, it SHALL listen on a configurable
transport (stdio for local CLI clients, Streamable HTTP for network clients).

#### Scenario: Enable MCP server
- **WHEN** a user enables the MCP server in settings
- **THEN** the server SHALL start and report its endpoint in settings
- **THEN** MCP clients SHALL be able to connect and list available tools

### Requirement: Headless Mode

The system SHALL provide a headless mode (`lumenark-mcp` binary) that runs
the MCP server without the desktop UI, operating on a specified catalog file.

#### Scenario: Headless server
- **WHEN** a user runs `lumenark-mcp --catalog /path/to/catalog.lumcat`
- **THEN** the MCP server SHALL start without launching any UI
- **THEN** all catalog operations SHALL be available

### Requirement: Library Tools

The MCP server SHALL expose the following library operations as tools:

- `library_search` — full-text search with filters (rating, keywords, labels,
  date range, camera, lens)
- `library_get_image` — get metadata and edit graph summary for an image
- `library_list_folders` — list all virtual and smart folders
- `library_create_folder` — create a virtual or smart folder
- `library_add_tags` — add keywords to one or more images
- `library_set_rating` — set star rating on images
- `library_set_label` — set color label on images
- `library_flag` — set pick/reject flags

#### Scenario: Search via MCP
- **WHEN** an MCP client calls `library_search` with query "sunset rating>=4"
- **THEN** the server SHALL return matching image IDs, thumbnails, and
  summary metadata

### Requirement: Develop Tools

The MCP server SHALL expose the following develop/editing operations:

- `develop_get_edit_graph` — retrieve the full layer stack for an image
- `develop_apply_preset` — apply a develop preset to images
- `develop_create_layer` — add an adjustment layer with optional mask
- `develop_set_layer_param` — modify a parameter on an existing layer
- `develop_export_render` — render and return a preview image

#### Scenario: Apply preset via MCP
- **WHEN** an MCP client calls `develop_apply_preset` with preset "Portrait Pro"
  on a set of image IDs
- **THEN** the preset SHALL be applied to each image's edit graph
- **THEN** the operation SHALL be recorded in each image's history

### Requirement: Export Tools

The MCP server SHALL expose export operations:

- `export_images` — export images with a named preset or explicit settings
- `export_status` — check the status of an export job

#### Scenario: Export via MCP
- **WHEN** an MCP client calls `export_images` with image IDs and preset
  "Web Gallery"
- **THEN** a background export job SHALL be queued
- **THEN** the tool SHALL return a job ID for status polling

### Requirement: AI Tools

The MCP server SHALL expose AI capabilities as tools, respecting the user's
per-capability provider routing:

- `ai_denoise` — apply AI denoise
- `ai_sharpen` — apply AI sharpening
- `ai_mask_subject` — generate a subject mask
- `ai_mask_sky` — generate a sky mask
- `ai_auto_tag` — generate keyword suggestions
- `ai_cull` — analyze images for culling (focus, eyes, exposure)
- `ai_natural_edit` — apply a natural-language edit instruction

#### Scenario: AI cull via MCP
- **WHEN** an MCP client calls `ai_cull` on a set of image IDs
- **THEN** each image SHALL be analyzed by the configured culling provider
- **THEN** results SHALL include focus score, eye detection, and exposure
  assessment per image

### Requirement: Import Tools

The MCP server SHALL expose import operations:

- `import_folder` — import a folder into the catalog
- `import_status` — check import job status

### Requirement: MCP Resources

The MCP server SHALL expose the following as resources:

- `lumenark://catalog/schema` — catalog database schema
- `lumenark://image/{id}/thumbnail` — image thumbnail
- `lumenark://image/{id}/edit-graph` — full edit graph JSON
- `lumenark://presets` — list of available develop/export presets

### Requirement: MCP Prompts

The MCP server SHALL provide pre-built prompt templates for common workflows:

- `cull-shoot` — guide an agent through culling a photo shoot
- `export-web-gallery` — guide an agent through exporting a web gallery
- `batch-retouch` — guide an agent through applying retouching presets

### Requirement: Authentication and Safety

The MCP server SHALL support an optional authentication token for HTTP
transports. Destructive operations (delete, overwrite originals) SHALL NOT
be exposed as MCP tools. All write operations SHALL be logged to an
audit trail visible in the application.

#### Scenario: Reject destructive tool
- **WHEN** an MCP client attempts to call a tool that would delete original
  files
- **THEN** the tool SHALL NOT exist in the tool list
- **THEN** no destructive file operation SHALL be possible via MCP

### Requirement: Operator Confirmation for Remote Writes

When the MCP server is exposed over a network transport (not stdio), write
operations SHALL require either an authentication token or explicit user
confirmation in the desktop UI.

#### Scenario: Network write without token
- **WHEN** an unauthenticated network client attempts a write operation
- **THEN** the operation SHALL be rejected with an authentication error

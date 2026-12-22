## ADDED Requirements

### Requirement: Frontend-Independent Application Logic

Import, edit, and export workflows SHALL be implemented in a crate without UI
dependencies, so that every frontend (desktop, CLI, MCP) shares the same behavior.

#### Scenario: Second frontend
- **WHEN** a non-UI frontend opens, edits, or exports an image
- **THEN** it SHALL use the same application-layer operations as the desktop app
- **THEN** the same safety checks for original files SHALL apply

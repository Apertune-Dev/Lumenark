## MODIFIED Requirements

### Requirement: AI via MCP

AI features of the application SHALL be available as MCP tools. Those that need a provider SHALL use the one of the
desktop UI, and need a permission of their own to send photos to another computer. See `mcp-server` spec.

#### Scenario: Same provider as in the application
- **WHEN** an MCP client uses an AI capability for which the user chose a provider
- **THEN** that provider SHALL process the request, if the user allowed it for assistants or it runs on this computer

#### Scenario: No provider chosen
- **WHEN** an MCP client uses an AI capability without a provider
- **THEN** the tool SHALL return an error
- **THEN** no other provider SHALL be used instead

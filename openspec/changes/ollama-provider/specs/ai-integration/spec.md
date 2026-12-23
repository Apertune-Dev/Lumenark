# AI Integration Spec Changes

## ADDED Requirements

### Requirement: Ollama Local Provider

The system SHALL provide an Ollama provider that communicates with a local
Ollama server over HTTP. The provider SHALL support AutoTagging, CullingAssist,
and NaturalLanguageEdit capabilities. The endpoint and model name SHALL be
user-configurable. The provider SHALL be considered local (not remote) since
Ollama runs on the user's machine.

#### Scenario: Auto-tagging with Ollama
- **WHEN** a user assigns the Ollama provider to AutoTagging and triggers it
- **THEN** the image SHALL be sent to the local Ollama server
- **THEN** keyword suggestions SHALL be returned from the vision model
- **THEN** no data SHALL leave the user's machine

#### Scenario: Ollama not running
- **WHEN** the Ollama server is not reachable
- **THEN** the health check SHALL report "Ollama is not running" clearly

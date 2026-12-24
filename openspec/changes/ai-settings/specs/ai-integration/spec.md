# AI Integration Spec Changes

## ADDED Requirements

### Requirement: AI Settings

The settings SHALL show only AI capabilities that the app uses, and only providers that can run them.
For Ollama, they SHALL contain its address and model.

#### Scenario: Feature that does not exist yet
- **WHEN** no function of the app uses a capability
- **THEN** the settings SHALL NOT offer a choice for it

#### Scenario: Check the connection
- **WHEN** a user checks the connection to Ollama
- **THEN** the settings SHALL show whether it can be reached and has the model, and how to fix it if not

#### Scenario: Auto-tagging is not set up
- **WHEN** a user starts auto-tagging without a provider
- **THEN** the settings SHALL open at the AI section, and no photo SHALL be sent

#### Scenario: Ollama on another computer
- **WHEN** the address of Ollama belongs to another computer
- **THEN** the settings SHALL say that photos are sent there
- **THEN** no photo SHALL be sent until the user allowed it for this address

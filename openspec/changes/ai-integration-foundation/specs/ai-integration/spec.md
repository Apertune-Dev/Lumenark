# AI Integration Spec Changes

## ADDED Requirements

### Requirement: Provider Abstraction (Foundation)

The system SHALL define a provider-agnostic `AiProvider` trait in a dedicated
`lumenark-ai` crate. The trait SHALL include: `id()`, `display_name()`,
`capabilities()`, `is_remote()`, `configure()`, `health_check()`, and `run()`.
All AI features SHALL route through this trait.

#### Scenario: Provider registration
- **WHEN** a provider implements the `AiProvider` trait and registers with the registry
- **THEN** the provider SHALL be discoverable by ID and listed in settings

### Requirement: Per-Capability Routing (Foundation)

The system SHALL store a routing table mapping each `AiCapability` to a provider
ID in user settings. The settings UI SHALL present this as a matrix of
capabilities × registered providers.

#### Scenario: Route a capability
- **WHEN** a user assigns a provider to a capability in settings
- **THEN** the routing SHALL be persisted and restored on restart

### Requirement: Remote Operation Warning (Foundation)

The system SHALL display a warning dialog before the first operation that
sends image data to a remote provider. The acknowledgement SHALL be persisted
in settings.

#### Scenario: First remote operation
- **WHEN** a user triggers an operation routed to a remote provider for the first time
- **THEN** a dialog SHALL explain that image data will leave the machine
- **THEN** the operation SHALL NOT proceed until the user acknowledges

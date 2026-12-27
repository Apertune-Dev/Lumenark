# AI Integration Delta

## ADDED Requirements

### Requirement: API Keys

API keys SHALL only be stored in the keychain of the operating system. They SHALL NOT be written to
settings, logs, backups, or settings profiles, or be shown after they were entered. A key SHALL only be sent
to the server that it was entered for, and only encrypted unless that is this computer.

#### Scenario: Changed address
- **WHEN** the address of a provider changes to another server, also by an imported settings profile
- **THEN** the key SHALL NOT be sent there, and the user SHALL be asked for a new one

#### Scenario: Server that sends requests elsewhere
- **WHEN** a hosted provider answers with a redirect
- **THEN** neither the key nor the photo SHALL be sent to the other address

#### Scenario: No keychain
- **WHEN** the system has no keychain that works
- **THEN** the key SHALL be kept until the app is closed, and the settings SHALL say so

#### Scenario: Remove a key
- **WHEN** a user removes a key
- **THEN** it SHALL be deleted from the keychain

## MODIFIED Requirements

### Requirement: Hosted Provider Support

The system SHALL support hosted AI providers including Mistral AI, Anthropic
Claude, and any OpenAI-compatible endpoint. Hosted providers SHALL require
explicit user configuration (API key, endpoint). The usual address and a model
SHALL be suggested for Mistral AI and Anthropic. Photos SHALL be reduced and sent
without metadata.

#### Scenario: Configure Mistral
- **WHEN** a user enters their Mistral API key in settings
- **THEN** the key SHALL be stored in the OS keychain, never in plaintext
- **THEN** Mistral providers SHALL become available for compatible capabilities

#### Scenario: Server without a key
- **WHEN** a user enters the address of an OpenAI-compatible server that needs no key
- **THEN** it SHALL be usable without one

#### Scenario: Busy provider
- **WHEN** a provider reports that it is busy or got too many requests
- **THEN** the request SHALL be sent again a few times, with growing delays or the delay that the provider asks for

### Requirement: Provider Health Check

The system SHALL provide a health check for each configured provider,
reporting availability, latency, and configuration validity in settings. It SHALL
NOT send a photo.

#### Scenario: Invalid API key
- **WHEN** a hosted provider's API key is invalid or expired
- **THEN** the health check SHALL report the error clearly in settings
- **THEN** operations routed to that provider SHALL fail with a actionable
  error message

#### Scenario: Unsuitable model
- **WHEN** the provider does not have the model, or says that it cannot see photos
- **THEN** the health check SHALL say so

### Requirement: Remote Operation Warning

The system SHALL display a clear warning before the first operation that
sends image data to a remote provider, and SHALL show a persistent "cloud"
indicator in the UI whenever a remote provider is active for the current
operation. A permission SHALL only be valid for the server that it was given for.

#### Scenario: First remote operation
- **WHEN** a user triggers an operation routed to a hosted provider for the
  first time
- **THEN** the settings SHALL open and explain that photos will leave the machine, and which server gets them
- **THEN** the operation SHALL NOT proceed until the user allows it

#### Scenario: Another address
- **WHEN** the address of a provider changes to another server
- **THEN** no photo SHALL be sent until the user allowed it for that server

### Requirement: Auto-Tagging UI

The system SHALL provide an "Auto-Tag" button in the Library details panel
that sends selected photos to the AI provider assigned to the AutoTagging
capability and applies the returned keywords to the photos in the catalog.

#### Scenario: Auto-tag selected photos
- **WHEN** a user selects photos and clicks "Auto-Tag"
- **THEN** each photo SHALL be sent to the assigned provider
- **THEN** returned keywords SHALL be created (if needed) and assigned to each photo
- **THEN** progress SHALL be visible in the status bar

#### Scenario: No provider assigned
- **WHEN** a user clicks "Auto-Tag" with no provider assigned to AutoTagging
- **THEN** an error SHALL direct the user to configure a provider in Settings

#### Scenario: Remote provider warning
- **WHEN** the assigned provider is remote and the user has not acknowledged
  the cloud warning
- **THEN** the operation SHALL NOT proceed
- **THEN** an error SHALL direct the user to acknowledge the warning in Settings

#### Scenario: Many photos
- **WHEN** a user starts auto-tagging for several photos
- **THEN** the status bar SHALL show the provider, how many photos are done, and a way to stop
- **THEN** stopping SHALL abort the current request and keep the keywords that were already added

#### Scenario: All photos would fail
- **WHEN** the provider cannot process any photo, for example because the key is wrong, or several photos fail one after another
- **THEN** no more photos SHALL be sent, and the reason SHALL be shown

### Requirement: AI Settings

The settings SHALL show only AI capabilities that the app uses, and only providers that can run them.
For Ollama, they SHALL contain its address and model, and for hosted providers also the API key.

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

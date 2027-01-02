# AI Integration Spec

## Purpose

Pluggable AI provider system supporting local models and hosted APIs, with
per-capability routing configured by the user. See `docs/ai-integration.md`
for the full design document.

## Requirements

### Requirement: Provider Abstraction

The system SHALL define a provider-agnostic `AiProvider` trait. All AI
features SHALL route through this trait. No AI feature SHALL call a specific
provider's API directly.

#### Scenario: Add new provider
- **WHEN** a developer implements the `AiProvider` trait for a new backend
- **THEN** the provider SHALL be usable for any capability it declares
  without changes to feature code

#### Scenario: Provider registration
- **WHEN** a provider implements the `AiProvider` trait and registers with the registry
- **THEN** the provider SHALL be discoverable by ID and listed in settings

### Requirement: Local Provider Support

The system SHALL support fully local AI inference using `candle` (pure Rust)
and/or `ort` (ONNX Runtime). Local providers SHALL operate entirely offline
with no network communication.

#### Scenario: Local denoise
- **WHEN** a user runs AI denoise with a local ONNX provider configured
- **THEN** the inference SHALL run on the user's hardware
- **THEN** no network connection SHALL be made
- **THEN** the result SHALL be returned as a rendered image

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

### Requirement: Per-Capability Routing

The system SHALL allow the user to assign a specific provider to each AI
capability independently (e.g. denoise → local ONNX, auto-tagging → Mistral,
culling → Ollama).

#### Scenario: Route capabilities differently
- **WHEN** a user sets denoise to a local provider and auto-tagging to Mistral
- **THEN** denoise operations SHALL run locally with no network activity
- **THEN** auto-tagging operations SHALL use the Mistral API

#### Scenario: Route a capability
- **WHEN** a user assigns a provider to a capability in settings
- **THEN** the routing SHALL be persisted and restored on restart

### Requirement: Supported AI Capabilities

The system SHALL define the following AI capabilities, each routable to any
compatible provider:

- **Denoise** — AI-based noise reduction
- **Sharpen** — AI-based detail enhancement / deblurring
- **Super Resolution** — AI upscaling
- **Subject Masking** — AI subject detection for masks
- **Sky Masking** — AI sky detection for masks
- **Background Masking** — AI background detection for masks
- **Auto-Tagging** — AI keyword suggestions from image content
- **Culling Assist** — AI detection of closed eyes, soft focus, missed flash
- **Content-Aware Remove** — generative object removal / heal
- **Natural Language Edit** — text-instruction-driven edit graph modifications

#### Scenario: Capability without provider
- **WHEN** a user triggers a capability with no provider assigned
- **THEN** the system SHALL prompt the user to configure a provider
- **THEN** the operation SHALL NOT proceed until a provider is assigned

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

### Requirement: AI Operations as Layers

AI operations that modify images SHALL be non-destructive parts of the edit graph, not destructive pixel operations.
Sharpening SHALL be an adjustment of the whole photo or of a layer. Content-aware remove SHALL be applied as layers. Noise removal
SHALL be a setting for the whole photo, before all other edits. Enlargement SHALL be a setting for the whole photo, after all other edits.

#### Scenario: AI denoise is not destructive
- **WHEN** a user applies AI denoise
- **THEN** the edit graph SHALL contain its amount, and not the pixels of the result
- **THEN** it SHALL be possible to turn it off, change its amount, and undo it

### Requirement: Built-in Noise Removal Network

The system SHALL contain a neural network that removes noise. It SHALL work without configuration, provider, download,
or network connection. It SHALL run on the graphics card, and on the processor if there is none or if the card
fails. The user SHALL be told if the card failed.

#### Scenario: Computer without a graphics card
- **WHEN** a user removes noise on a computer without a graphics card
- **THEN** the processor SHALL do it, with the progress shown

#### Scenario: Stopping
- **WHEN** a user turns noise removal off or opens another photo while the network runs
- **THEN** it SHALL stop within 3 seconds

#### Scenario: Better network
- **WHEN** a later version of the app has a better network
- **THEN** photos that were edited before SHALL still look the same

### Requirement: Built-in Sharpening Network

The system SHALL contain a neural network that makes photos sharper that are a little out of focus, moved, or soft because of the
lens. It SHALL work without configuration, provider, download, or network connection. It SHALL run on the graphics card, and on the
processor if there is none or if the card fails. The user SHALL be told if the card failed. It SHALL only change how bright the
pixels of a photo are, so that it adds no colors. It SHALL be trained only with photos whose license allows commercial use and
changes, and SHALL NOT restrict what users do with the results.

#### Scenario: Computer without a graphics card
- **WHEN** a user sharpens a photo on a computer without a graphics card
- **THEN** the processor SHALL do it, with the progress shown

#### Scenario: Photo that is already sharp
- **WHEN** a user sharpens a photo that is already sharp
- **THEN** it SHALL stay almost the same, without bright or dark lines along its edges

#### Scenario: Borders of the calculated squares
- **WHEN** a photo is larger than what the network gets at once
- **THEN** the places where two squares meet SHALL NOT be visible

#### Scenario: Stopping
- **WHEN** a user turns the sharpening off or opens another photo while the network runs
- **THEN** it SHALL stop within 3 seconds

#### Scenario: Better network
- **WHEN** a later version of the app has a better network
- **THEN** photos that were edited before SHALL still look the same

### Requirement: Built-in Enlargement Network

The system SHALL contain a neural network that doubles the size of a photo. It SHALL work without configuration, provider, download, or
network connection. It SHALL run on the graphics card, and on the processor if there is none or if the card
fails. It SHALL keep light that is brighter than white and colors outside of sRGB. It SHALL be trained only with photos whose license allows
commercial use and changes, and SHALL NOT restrict what users do with the results.

#### Scenario: Without a graphics card
- **WHEN** a user enlarges a photo on a computer without a graphics card
- **THEN** the processor SHALL do it, with visible progress

#### Scenario: Borders of the calculated squares
- **WHEN** a photo is larger than what the network gets at once
- **THEN** the places where two squares meet SHALL NOT be visible

#### Scenario: Better network for edits
- **WHEN** a later version of the app has a better network
- **THEN** photos whose edits enlarged them before SHALL still look the same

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

### Requirement: No Telemetry

AI operations SHALL NOT transmit usage data, image data, or metadata to any
party other than the explicitly configured provider for that operation.

#### Scenario: Local provider
- **WHEN** a provider that runs on the computer processes a photo
- **THEN** nothing about the photo or the operation SHALL be sent to another computer

### Requirement: Cancellation

Long-running AI operations SHALL support cancellation. Cancelling SHALL
terminate the operation within 3 seconds for local providers and SHALL abort
the HTTP request for hosted providers.

#### Scenario: Cancel local inference
- **WHEN** a user cancels a local super-resolution operation in progress
- **THEN** the inference SHALL stop within 3 seconds
- **THEN** no layer SHALL be created

### Requirement: Ollama Local Provider

The system SHALL provide an Ollama provider that communicates with a local
Ollama server over HTTP. The provider SHALL support AutoTagging, CullingAssist,
and NaturalLanguageEdit capabilities. The endpoint and model name SHALL be
user-configurable. The provider SHALL be considered local (not remote) unless
its address belongs to another computer.

#### Scenario: Auto-tagging with Ollama
- **WHEN** a user assigns the Ollama provider on this computer to AutoTagging and triggers it
- **THEN** the image SHALL be sent to the local Ollama server
- **THEN** keyword suggestions SHALL be returned from the vision model
- **THEN** no data SHALL leave the user's machine

#### Scenario: Ollama not running
- **WHEN** the Ollama server is not reachable
- **THEN** the health check SHALL report "Ollama is not running" clearly

### Requirement: Built-in Denoise Provider

The system SHALL provide a built-in denoise provider that wraps the existing
multi-scale noise reduction algorithm. The provider SHALL support the Denoise
capability with luminance, color, and detail parameters (0-100 scale). The
provider SHALL operate entirely locally with no network communication.

#### Scenario: Denoise with built-in provider
- **WHEN** a user assigns the built-in provider to Denoise and triggers it
- **THEN** the image SHALL be denoised using the multi-scale algorithm
- **THEN** the result SHALL be returned as a PNG-encoded image
- **THEN** no network connection SHALL be made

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

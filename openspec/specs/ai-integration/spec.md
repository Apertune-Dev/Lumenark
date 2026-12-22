# AI Integration Spec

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

### Requirement: Local Provider Support

The system SHALL support fully local AI inference using `candle` (pure Rust)
and/or `ort` (ONNX Runtime). Local providers SHALL operate entirely offline
with no network communication.

#### Scenario: Local denoise
- **WHEN** a user runs AI denoise with a local ONNX provider configured
- **THEN** the inference SHALL run on the user's hardware
- **THEN** no network connection SHALL be made
- **THEN** the result SHALL be returned as a rendered image or adjustment layer

### Requirement: Hosted Provider Support

The system SHALL support hosted AI providers including Mistral AI, Anthropic
Claude, and any OpenAI-compatible endpoint. Hosted providers SHALL require
explicit user configuration (API key, endpoint).

#### Scenario: Configure Mistral
- **WHEN** a user enters their Mistral API key in settings
- **THEN** the key SHALL be stored in the OS keychain, never in plaintext
- **THEN** Mistral providers SHALL become available for compatible capabilities

### Requirement: Per-Capability Routing

The system SHALL allow the user to assign a specific provider to each AI
capability independently (e.g. denoise → local ONNX, auto-tagging → Mistral,
culling → Ollama).

#### Scenario: Route capabilities differently
- **WHEN** a user sets denoise to a local provider and auto-tagging to Mistral
- **THEN** denoise operations SHALL run locally with no network activity
- **THEN** auto-tagging operations SHALL use the Mistral API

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
reporting availability, latency, and configuration validity in settings.

#### Scenario: Invalid API key
- **WHEN** a hosted provider's API key is invalid or expired
- **THEN** the health check SHALL report the error clearly in settings
- **THEN** operations routed to that provider SHALL fail with a actionable
  error message

### Requirement: Remote Operation Warning

The system SHALL display a clear warning before the first operation that
sends image data to a remote provider, and SHALL show a persistent "cloud"
indicator in the UI whenever a remote provider is active for the current
operation.

#### Scenario: First remote operation
- **WHEN** a user triggers an operation routed to a hosted provider for the
  first time
- **THEN** a dialog SHALL explain that image data will leave the machine
- **THEN** the operation SHALL NOT proceed until the user acknowledges

### Requirement: AI Operations as Layers

AI operations that modify images (denoise, sharpen, super resolution,
content-aware remove) SHALL be applied as non-destructive layers in the edit
graph, not as destructive pixel operations.

#### Scenario: AI denoise as layer
- **WHEN** a user applies AI denoise
- **THEN** a new layer SHALL be created containing the denoise result
- **THEN** the layer SHALL be toggleable, maskable, and adjustable in opacity

### Requirement: AI via MCP

AI capabilities SHALL be exposed as MCP tools, respecting the same per-capability
provider routing as the desktop UI. See `mcp-server` spec.

### Requirement: No Telemetry

AI operations SHALL NOT transmit usage data, image data, or metadata to any
party other than the explicitly configured provider for that operation.

### Requirement: Cancellation

Long-running AI operations SHALL support cancellation. Cancelling SHALL
terminate the operation within 3 seconds for local providers and SHALL abort
the HTTP request for hosted providers.

#### Scenario: Cancel local inference
- **WHEN** a user cancels a local super-resolution operation in progress
- **THEN** the inference SHALL stop within 3 seconds
- **THEN** no layer SHALL be created

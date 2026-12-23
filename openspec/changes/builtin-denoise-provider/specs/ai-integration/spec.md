# AI Integration Spec Changes

## ADDED Requirements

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

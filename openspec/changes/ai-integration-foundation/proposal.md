# Proposal: AI Integration Foundation

## Why

The AI integration spec (`openspec/specs/ai-integration/spec.md`) defines a
pluggable provider system with 10 AI capabilities and 6 provider types. None
of it is implemented. This change builds the **foundation**: the provider
trait, capability enum, routing table, settings, and UI. Real AI providers
(Ollama, Mistral, candle/ONNX) and AI capabilities (denoise, masking, tagging)
are follow-up changes that plug into this foundation.

## What Changes

- **`AiProvider` trait** — provider-agnostic interface all AI features route through
- **`AiCapability` enum** — the 10 capabilities from the spec
- **Provider registry** — register and look up providers by ID
- **Routing table** — map each capability to a provider ID in settings
- **AI settings UI** — matrix of capabilities × providers with cloud indicators
- **Cloud warning dialog** — shown before first remote operation
- **Health check framework** — report provider availability in settings
- **Stub provider** — a no-op provider for testing the routing without real models

## Decisions

- New crate `lumenark-ai` for the provider trait and types (keeps `lumenark-image`
  free of AI dependencies)
- `async-trait` for the provider trait (already a documented dependency)
- API keys stored via `keyring` crate (OS keychain), never in plaintext
- Settings store provider configs and routing as JSON (alongside existing settings)

## Not in this change

- Real AI providers (Ollama, Mistral, Claude, candle, ONNX) — follow-up PRs
- Real AI capabilities (denoise, sharpen, masking, tagging, etc.) — follow-up PRs
- MCP exposure of AI tools — depends on MCP server (not yet built)
- AI operations as layers in the edit graph — depends on real capabilities

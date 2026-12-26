# ADR-010: AI Provider Trait Abstraction

**Status:** Accepted
**Date:** 2025-01 (spec phase)

## Context
AI features (denoise, masking, tagging) need to support multiple backends:
local models (candle, ONNX) and hosted APIs (Mistral, Claude, OpenAI).
Users must be able to route each capability to their preferred provider.

## Decision
Define an `AiProvider` async trait. All AI features route through this
trait. Providers register themselves with capabilities they support.
Per-capability routing is stored in user settings.

## Rationale:
- **Extensible:** New providers implement one trait
- **User choice:** Per-capability routing (denoise→local, tagging→cloud)
- **Local-first:** Every capability must have a local option
- **Testable:** Mock providers for testing

## Alternatives Considered:
- **Hardcoded providers:** Rejected — inflexible, vendor lock-in
- **Plugin system for AI:** Deferred — trait approach is simpler for v1

## Consequences:
- Need to design the trait carefully (it's a core abstraction)
- Provider configuration (API keys, model paths) needs secure storage
- Error handling must distinguish provider errors from feature errors

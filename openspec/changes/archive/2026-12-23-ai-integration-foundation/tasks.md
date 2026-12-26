# Tasks: AI Integration Foundation

- [x] Create `lumenark-ai` crate with provider trait and types
- [x] Define `AiCapability` enum (10 capabilities)
- [x] Define `AiRequest`, `AiResponse`, `AiResult` types
- [x] Define `AiProvider` trait with async methods
- [x] Create provider registry (register, lookup, list)
- [x] Implement stub provider for testing
- [x] Add `AiSettings` to app settings (routing, provider configs)
- [x] Add AI section to settings UI (capability × provider matrix)
- [x] Add cloud warning acknowledgement checkbox in settings
- [x] Add crate to workspace and docs/dependencies.md
- [x] Tests: provider registration, routing lookup, stub provider (11 tests)

## Deferred (follow-up PRs)

- [ ] Ollama provider (local LLM server via HTTP)
- [ ] Mistral provider (hosted API)
- [ ] Candle/ONNX provider (local inference)
- [ ] Real AI capabilities (denoise, masking, tagging, etc.)
- [ ] Cloud warning dialog (currently a checkbox in settings)
- [ ] Health check display in settings UI
- [ ] MCP exposure of AI tools
- [ ] AI operations as layers in the edit graph

## Archived

What is still missing is listed under the known gaps in [`docs/roadmap.md`](../../../../docs/roadmap.md). Checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).

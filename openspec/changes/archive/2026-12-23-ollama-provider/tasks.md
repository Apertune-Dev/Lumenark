# Tasks: Ollama Provider

- [x] Add `reqwest` and `base64` to workspace dependencies
- [x] Implement `OllamaProvider` in `crates/lumenark-ai/src/ollama.rs`
- [x] Support AutoTagging, CullingAssist, NaturalLanguageEdit capabilities
- [x] Health check via `GET /api/tags`
- [x] Base64 image encoding for vision requests
- [x] Register Ollama provider at app startup
- [x] Tests: request building, response parsing, error handling (12 tests)
- [x] Update docs/dependencies.md

## Deferred

- [ ] Provider config UI (endpoint, model name fields in settings)
- [ ] Health check display in settings UI

## Archived

What is still missing is listed under the known gaps in [`docs/roadmap.md`](../../../../docs/roadmap.md). Checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).

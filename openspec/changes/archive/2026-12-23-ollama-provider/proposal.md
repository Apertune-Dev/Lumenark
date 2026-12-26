# Proposal: Ollama Provider

## Why

The AI integration foundation (`lumenark-ai`) defines the provider trait and
routing, but no real providers exist yet. Ollama is the easiest real provider
to implement: it runs as a local HTTP server on the user's machine (default
`localhost:11434`) and requires no new C dependencies — just HTTP calls.

Ollama enables text-based AI capabilities immediately:
- **Auto-Tagging** — send image to a vision model (LLaVA, BakLLaVA), get keywords
- **Natural Language Edit** — send instructions to a vision-language model
- **Culling Assist** — ask a vision model to rate focus, exposure, closed eyes

Image-to-image capabilities (denoise, sharpen, super-resolution) are not
supported by Ollama — those need ONNX or candle providers (follow-up changes).

## What Changes

- **`OllamaProvider`** in `lumenark-ai` — HTTP client for Ollama's API
- Supports `AutoTagging`, `CullingAssist`, and `NaturalLanguageEdit` capabilities
- Configurable endpoint (default `http://localhost:11434`) and model name
- Health check pings `/api/tags` to list available models
- Registered at app startup alongside the stub provider
- `reqwest` added as workspace dependency (already documented in dependencies.md)

## Decisions

- Uses `reqwest` with `rustls` (no OpenSSL dependency)
- Images sent as base64-encoded PNG in the request JSON
- Model name is user-configurable (e.g. "llava", "bakllava", "llava-phi3")
- Runs entirely on localhost — `is_remote()` returns `false` (Ollama is local)

## Not in this change

- Image-to-image capabilities (denoise, sharpen, etc.) — need ONNX/candle
- Model auto-download — user must pull models via `ollama pull` themselves
- Streaming responses — single-shot request/response only

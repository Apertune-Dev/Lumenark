# Design: Ollama Provider

## Parts

| Part | File |
|---|---|
| Ollama provider implementation | `crates/lumenark-ai/src/ollama.rs` |
| Register in app startup | `crates/lumenark-app/src/app.rs` |

## Ollama API

Ollama exposes an HTTP API on `localhost:11434`:

- `GET /api/tags` — list downloaded models (for health check)
- `POST /api/generate` — generate text from a prompt + optional image

### Request format (`POST /api/generate`)

```json
{
  "model": "llava",
  "prompt": "Describe this image with 3-5 keywords",
  "images": ["<base64-encoded PNG>"],
  "stream": false
}
```

### Response format

```json
{
  "model": "llava",
  "response": "mountain, landscape, sunset, hiking, nature",
  "done": true
}
```

## Provider Implementation

```rust
pub struct OllamaProvider {
    endpoint: String,       // default: "http://localhost:11434"
    model: String,          // default: "llava"
    client: reqwest::Client,
}
```

### Capabilities

- `AutoTagging` — prompt: "List 3-5 keywords for this photo, comma-separated"
- `CullingAssist` — prompt: "Rate this photo 1-5 for: focus, exposure, closed eyes"
- `NaturalLanguageEdit` — prompt: user's text instruction

### Health Check

`GET {endpoint}/api/tags` — returns 200 with model list if Ollama is running.
Reports available models in the health message.

### Image Encoding

Images are sent as base64-encoded PNG. The `ImagePayload.png_bytes` field
already contains PNG data, so we just base64-encode it.

### Error Handling

- Connection refused → "Ollama is not running. Start it with `ollama serve`."
- Model not found → "Model '{model}' not found. Pull it with `ollama pull {model}`."
- Timeout → configurable, default 120 seconds for vision models

## Dependencies

- `reqwest` with `rustls-tls` and `json` features (no OpenSSL)
- `base64` for image encoding

# Proposal: Wire AI Capabilities to UI

## Why

The AI integration foundation (provider trait, routing, settings) is complete,
and four providers are registered (Stub, Ollama, BuiltinDenoise, ONNX). But no
UI actually triggers AI operations. This change wires the first capability
end-to-end: **Auto-Tagging** in the Library.

## What Changes

- **"Auto-Tag" button** in the Library details panel (when photos are selected)
- Loads each selected photo at thumbnail size, encodes as PNG
- Sends to the provider assigned to AutoTagging in settings
- Creates/assigns returned keywords in the catalog
- Shows progress and results in the status bar
- Cloud warning check before sending data to remote providers

## Decisions

- Uses thumbnail-size images (fast, sufficient for tagging)
- Keywords are created hierarchically if they contain "/" (existing behavior)
- One task per photo (parallel processing)
- Provider lookup uses the existing routing table
- If no provider is assigned, shows a helpful error message

## Not in this change

- AI Denoise in Detail tab (follow-up)
- Culling Assist in Library loupe (follow-up)
- Natural Language Edit in Develop (follow-up)
- Batch auto-tagging progress dialog (status bar is sufficient for now)

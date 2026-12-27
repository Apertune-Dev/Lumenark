# Proposal: Hosted AI Providers

## Why

- Keywords could only be suggested with Ollama, which needs a fast computer and another program
- One hosted provider is a goal for version 1.0 (`docs/vision.md`)
- Suggesting keywords for many photos showed no progress and could not be stopped, which matters more if each photo costs money

## What Changes

- Mistral AI, Anthropic Claude, and servers with the interface of OpenAI can suggest keywords
- API keys are stored in the keychain of the system, and belong to one server (ADR-054)
- The permission to send photos belongs to one server, instead of being reset when somebody types in the address field
- The status bar shows the provider, a cloud if photos leave the computer, the progress, and a button to stop
- If all photos would fail, the app stops and says why
- Photos are sent as JPEG instead of PNG, which is much smaller

## Impact

- `lumenark-ai`, `lumenark-services`, and `lumenark-app`
- New libraries: `keyring-core` and one store for each system
- Users who allowed sending photos to Ollama on another computer must allow it once more

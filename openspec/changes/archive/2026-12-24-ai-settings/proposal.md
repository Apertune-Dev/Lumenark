# Proposal: Honest AI Settings

## Summary

Show only AI features that work in the settings, and let the user set up Ollama there.

## Why

The settings offered a choice for ten AI features, but only auto-tagging exists. They listed a provider
for tests that does nothing, and one that cannot run models yet. The address and model of Ollama could
not be changed. Checking the connection was not possible, and would not have found the default model.

Auto-tagging itself never worked in the app: the runtime for background tasks had no network support, so
each request ended with a panic that nobody saw.

## Out of scope

- New AI features. Each one appears in the settings once the app uses it
- Hosted providers and their keys

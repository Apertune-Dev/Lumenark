# Proposal: AI Noise Removal

## Why
Photos taken with little light need stronger noise removal than sliders can give without losing details. The project owner asked for
one that runs on the computer. The foundation for models exists, but nothing uses it.

## What Changes
- **AI noise removal** in the Detail tab of Develop, with an amount. It works for RAW photos and others
- A small network that was made for this project is part of the app
- Exports, comparisons, pasted edits, and pictures for assistants use it
- The spec no longer asks for a layer with the result, because of its size (ADR-057)

## Out of Scope
- Making photos larger, and sharpening with a network
- Limiting it to a part of the photo
- Choosing another network, or a provider
- Turning it on through MCP

# ADR-006: tokio for Async Runtime

**Status:** Accepted
**Date:** 2025-01 (spec phase)

## Context
Need async I/O for file operations, network requests (AI providers, MCP),
and background job processing without blocking the UI thread.

## Decision
Use `tokio` as the async runtime with `tokio-util` for cancellation tokens.

## Rationale:
- **Ecosystem standard:** Most Rust async crates target tokio
- **Mature:** Battle-tested, extensive documentation
- **Compatible:** Works with `reqwest`, `rmcp`, `sqlx` (if needed), etc.
- **Cancellation:** `CancellationToken` for clean async operation cancellation

## Alternatives Considered:
- **async-std:** Rejected — smaller ecosystem
- **smol:** Rejected — less suitable for large applications
- **No async (threads only):** Rejected — harder to compose, no cancellation

## Consequences:
- UI thread must never `block_on` — use channels to communicate
- Need careful boundary between async (I/O) and sync (CPU/GPU compute)
- `egui` is synchronous — need to bridge async results back to UI thread

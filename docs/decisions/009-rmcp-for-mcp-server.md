# ADR-009: rmcp for MCP Server

**Status:** Accepted
**Date:** 2025-01 (spec phase)

## Context
Need to expose Lumenark's functionality via the Model Context Protocol
for AI agent integration.

## Decision
Use `rmcp` (the official Rust SDK for MCP) for the MCP server implementation.

## Rationale:
- **Official:** Maintained by the Model Context Protocol organization
- **Rust-native:** Idiomatic Rust API with procedural macros
- **Transport support:** stdio and Streamable HTTP
- **Feature complete:** Tools, resources, prompts, sampling

## Alternatives Considered:
- **Custom implementation:** Rejected — protocol complexity, maintenance burden
- **TypeScript SDK via sidecar:** Rejected — adds Node.js dependency

## Consequences:
- MCP server runs embedded in the desktop app or as standalone binary
- Tool definitions use `rmcp` macros
- Need to handle MCP protocol versioning

# Proposal: Ship the MCP Server Only in the App

## Why
Releases had separate packages of `lumenark-mcp`, although the app already contains the server. The project owner wants only one.

## What Changes
- Releases contain only the app, with the server as `lumenark mcp` (ADR-062)
- The program `lumenark-mcp` stays for development and tests

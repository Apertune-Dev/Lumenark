# ADR-062: Releases Contain the MCP Server Only in the App

**Status:** Accepted
**Date:** 2026-12

## Context
ADR-055 made the MCP server a part of the app (`lumenark mcp`), and kept a program of its own for computers without a screen.
The release tool packages every program of the workspace, so each release also had an archive for every system and four
installers of `lumenark-mcp`. The project owner decided that the server should only ship as a part of the app.

## Decision
1. **Releases contain only the app.** `lumenark-mcp` has `dist = false`, and the check of the installers expects only `lumenark-app`
2. **The program in the crate `lumenark-mcp` stays for development and tests.** Its test starts it as a process like an assistant does

## Rationale
Two downloads for the same server confuse users, and their versions can differ, although both change the same catalog.
`lumenark mcp --catalog <path>` opens no window, so it also works on computers without a screen.

## Alternatives Considered
- **Removing the program completely:** The test would have to build the whole app to start a server
- **Only hiding the files from the release page:** They would still be built for six systems with every release

## Consequences
- Releases are smaller and build faster
- Users who installed `lumenark-mcp` from 1.0.0-alpha2 have to use `lumenark mcp` from the app. The options are the same

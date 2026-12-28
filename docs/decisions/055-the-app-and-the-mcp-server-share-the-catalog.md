# ADR-055: The App and the MCP Server Share the Catalog

**Status:** Accepted, changed by [ADR-062](062-releases-contain-the-mcp-server-only-in-the-app.md): releases contain only the server in the app
**Date:** 2026-12

## Context
Assistants start an MCP server as a process of their own and talk to it over stdin and stdout. Until now, the user had to
close the app first: both kept the library in memory and did not notice changes of the other. If both edited the same photo,
the app could not save any more. Users also had to find a second program and the path of their catalog.

## Decision
1. **`lumenark mcp` is the MCP server.** It is part of the app, opens no window, and uses the catalog of the app. The code
   stays in the crate `lumenark-mcp`, which also builds a program without a user interface for computers without a screen
2. **The app and the server are separate processes that share the catalog file.** Either one can start or end first
3. **Nobody replaces edits that they do not know.** Saving edits checks in the same transaction that the history is still the
   one that was read. Otherwise, it fails with `EditedElsewhere`
4. **The user goes on, and nothing is lost.** If both edit a photo at the same time, the edits of the user are the current ones,
   and those of the assistant are a step in the history. An assistant gets an error instead and can try again
5. **The server reads the library again** before a request if SQLite reports a change by another connection. It also reads changed
   presets again
6. **The app looks for new records in the audit log** once per second, and shows what the assistant changed

## Rationale
The catalog is already made for several connections, because background work in the app uses its own. SQLite does the locking, also
after a crash of one side. The audit log contains every change by an assistant and only those, so the own background work of the app
does not make it read a large library again.

## Alternatives Considered
- **A server inside of the running app, and a small program that forwards requests to it:** One owner of all data, but assistants
  would need a second way for when the app is closed, and a safe change between both when the app starts or ends
- **Only one of both at a time, with a lock:** Safe, but the opposite of what users need
- **Streamable HTTP in the app:** Needs authentication, and assistants only work while the app is open. Still possible later

## Consequences
- Everything that saves edits must go through `History::save`
- Ratings and other values of the library have no such check. The last change counts
- Only one MCP server can use a catalog at a time, as before
- While one side reads a very large library, the other waits for a moment

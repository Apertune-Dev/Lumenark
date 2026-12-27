# Proposal: MCP Server Together with the App

## Why

- Users had to close the app before an assistant could use their library
- If both edited a photo, the app could not save its edits any more
- The server was another program, which needed the path of the catalog

## What Changes

- `lumenark mcp` starts the MCP server that is part of the app, with the catalog of the app
- The app and the server use the catalog at the same time and see the changes of the other
- Saving never replaces unknown edits. If both edit a photo, both versions are kept in the history
- **Settings > AI > Assistants** shows what to add to an assistant
- Two processes that start together after an update no longer both try to update the catalog

## Impact

- `lumenark-catalog`, `lumenark-services`, `lumenark-mcp`, and `lumenark-app`. No new library, and no change of the catalog format
- ADR-055. `lumenark-mcp` stays available for computers without a screen

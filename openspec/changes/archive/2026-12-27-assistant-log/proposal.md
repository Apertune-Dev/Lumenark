# Show What Assistants Changed

## Why

The MCP server records every change by an assistant in the audit log of the catalog, and the spec requires that the
application shows it. Until now only assistants could read it. The status bar tells about a change for a moment, so
nobody can check later what an assistant did.

## What Changes

- A window "Changes by assistants" lists the last 500 entries of the audit log. It opens from the menu and from
  **Settings > AI > Assistants**.
- Entries have readable names, such as "Rating: 4", and say if something failed or was refused. The complete text of the
  server is a tooltip.
- **Show** selects the photos of an entry in the Library.

## Impact

- Specs: `mcp-server`
- Code: `crates/lumenark-app/src/assistants/log.rs`
- No new dependencies, and no change of the catalog format.

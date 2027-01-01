# Proposal: Problem Reports

## Why

The way to a beta version needs testers with other graphics cards, cameras, Windows, and macOS. After a crash, they had
nothing to send: the log was only in the terminal, which apps on Windows and macOS do not have. The project owner asked for
this on 2027-01-01.

## What Changes

- Each session has a log file, which also contains panics with their stack
- After a crash, the next start asks whether to show a report about it
- **Report a problem…** in the menu shows a report with the version, the system, the graphics card, and the log. Users
  read it, change it, copy it, and open the form for bugs on GitHub

## Out of Scope

- Sending anything automatically
- Memory dumps of crashes in drivers and libraries. The log ends where they happened, without a stack
- The MCP server, whose log goes to its client

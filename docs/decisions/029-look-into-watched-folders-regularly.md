# ADR-029: Look into Watched Folders Regularly

**Status:** Accepted
**Date:** 2026-12

## Context
Photos should be imported as soon as they appear in a folder. `notify` was planned for this, which
uses events of the operating system.

## Decision
List the folder every second instead, on a thread of its own. If this takes long, wait four times
as long before the next time.

## Consequences
- It works in the same way everywhere, including network drives, which often send no events
- No new dependency
- Events do not tell when a file is complete, so the app would have to look at it repeatedly anyway
- Very large folders are read again and again while they are watched

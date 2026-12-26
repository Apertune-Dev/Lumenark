# Proposal: Resumable Imports

## Summary

Keep imports on disk while they run, so that they can continue after the application was closed or
crashed, or after a drive was disconnected.

## Why

The import spec requires that the import queue survives a restart, and that cancelled imports are in
a job history. So far, an import and its progress existed only in memory. Starting it again skips
files that the library has, but not those that the user wanted to keep twice, and a crash during a
copy leaves an incomplete file in the destination folder.

## Parts

1. The job store and the state machine, with imports from folders in the services layer
2. The desktop UI: progress, stop, continue, try again, and the job history
3. Imports from cameras, and `import_status` in the MCP server

## Out of scope

- Continuing an import without being asked
- Imports of watched folders and tethered sessions, which look for new files again anyway

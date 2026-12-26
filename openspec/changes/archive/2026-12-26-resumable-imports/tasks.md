# Tasks: Resumable Imports

## 1. Job store and state machine

- [x] Versioned files with atomic replacement, a journal, and a lock
- [x] States of jobs and files, and their recovery after a crash
- [x] Record storing and removing, and check them before continuing
- [x] Imports from folders in the services layer
- [x] Tests that end the import at each step, and with missing drives

## 2. Folder imports in the application

- [x] Run imports from folders through the store
- [x] Interrupt instead of cancel when the application closes
- [x] Offer to continue after a restart, and show why if that is not possible
- [x] Job history, trying failed files again, and forgetting old jobs
- [x] Clear the jobs when a backup is restored
- [ ] Check by hand on Windows and macOS

## 3. Cameras and automation

- [x] Recognize a camera again, and its files
- [x] Imports from cameras through the store
- [x] `import_status` in the MCP server
- [ ] Check by hand with a real camera

## Archived

The open checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).

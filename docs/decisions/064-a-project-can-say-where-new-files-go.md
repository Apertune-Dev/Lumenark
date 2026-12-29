# ADR-064: A Project Can Say Where New Files Go

**Status:** Accepted (decided by project owner)
**Date:** 2026-12

## Context
Projects are virtual folders (ADR-015), so they have no place on disk. Users who work in jobs have to choose the place for
imports, tethered sessions, and exports again for each one, and expect a folder with all files of a job, as in the
sessions of Capture One.

## Decision
1. **A project can have one folder on disk,** with a subfolder for originals and one for exports. It is optional, and a
   setting of this computer
2. **It only decides where new files go.** Choosing, changing, or removing it moves nothing, and neither does renaming or
   deleting the project. ADR-015 and ADR-036 stay as they are
3. **There is one library.** The folder contains files, but not the edits
4. **Folders of projects are separate.** None is the one of another project, inside of it, or around it
5. **A missing folder is never created again** without asking, because its drive may only be disconnected
6. **What a user chooses in a dialog wins** over the folder of the project, and is not remembered for other projects

## Rationale
- **Safe:** Files that exist cannot be lost, because nothing touches them
- **Expected:** Everything new of a job is together, and other programs can find it

## Alternatives Considered
- **A library file in each folder, as in Capture One:** Search, keywords, duplicates, backups, and a Hub need one library
- **Virtual folders that are the folders on disk:** Rejected in ADR-015
- **Subfolders for picks and rejected photos:** Their content would follow the flags, which moves originals. Smart folders
  do the same

## Consequences
- A photo of a project can be stored outside of its folder, for example if it was imported before
- A copy of the folder does not contain the edits. Taking a project along as one package needs another change
- The path is not valid on another computer, so it is not shared or a part of settings profiles
